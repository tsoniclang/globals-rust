use libz_sys::{
    deflate, deflateEnd, deflateInit2_, inflate, inflateEnd, inflateInit2_, inflateReset, voidpf,
    z_stream as Stream,
};
use std::{cell::RefCell, io, ptr::null_mut, rc::Rc};

unsafe extern "C" {
    safe fn calloc(count: usize, size: usize) -> voidpf;
    safe fn zlibVersion() -> *const std::ffi::c_char;
}
extern "C" fn allocate(_: voidpf, count: u32, size: u32) -> voidpf {
    // calloc checks the product and returns null on allocation failure.
    calloc(count as usize, size as usize)
}
// Only a live allocation from this codec may be released.
unsafe extern "C" fn release(_: voidpf, p: voidpf) {
    // zlib passes back a block from allocate exactly once.
    unsafe { libc::free(p) }
}
struct Codec {
    stream: Box<Stream>,
    block: Vec<u8>,
    input: Vec<u8>,
    decode: bool,
    members: bool,
    finish: bool,
    ended: bool,
}
impl Drop for Codec {
    fn drop(&mut self) {
        // SAFETY: only a successful init constructs Codec. The stream address is stable until drop.
        {
            if self.decode {
                unsafe { inflateEnd(&mut *self.stream) };
            } else {
                unsafe { deflateEnd(&mut *self.stream) };
            }
        }
    }
}
#[derive(Clone)]
pub struct NativeCodec(Rc<RefCell<Codec>>);
impl PartialEq for NativeCodec {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeCodec(window: i32, decompress: bool, members: bool) -> io::Result<NativeCodec> {
    if members && (!decompress || window != 31) {
        return Err(io::Error::other("Multiple members require a gzip decoder"));
    }
    let size = size_of::<Stream>() as i32;
    let mut stream = Box::new(Stream {
        next_in: null_mut(),
        avail_in: 0,
        total_in: 0,
        next_out: null_mut(),
        avail_out: 0,
        total_out: 0,
        msg: null_mut(),
        state: null_mut(),
        zalloc: allocate,
        zfree: release,
        opaque: null_mut(),
        data_type: 0,
        adler: 0,
        reserved: 0,
    });
    // SAFETY: the version pointer comes from this library and the boxed stream stays in place.
    let version = zlibVersion();
    let status = {
        if decompress {
            unsafe { inflateInit2_(&mut *stream, window, version, size) }
        } else {
            unsafe { deflateInit2_(&mut *stream, -1, 8, window, 8, 0, version, size) }
        }
    };
    if status != 0 {
        return Err(io::Error::other(format!(
            "Z_STREAM_ERROR: zlib initialization failed: {status}"
        )));
    }
    Ok(NativeCodec(Rc::new(RefCell::new(Codec {
        stream,
        block: vec![0; 65536],
        input: vec![],
        decode: decompress,
        members,
        finish: false,
        ended: false,
    }))))
}
pub fn nativePut(codec: &NativeCodec, data: Vec<u8>, finish: bool) -> io::Result<()> {
    let mut c = codec.0.borrow_mut();
    if c.stream.avail_in != 0 {
        return Err(io::Error::other("Unconsumed compressed input"));
    }
    c.stream.avail_in = data.len().try_into().map_err(io::Error::other)?;
    c.input = data;
    c.finish = finish;
    c.stream.next_in = c.input.as_mut_ptr();
    Ok(())
}
pub fn nativeNext(codec: &NativeCodec) -> io::Result<Option<Vec<u8>>> {
    let c = &mut *codec.0.borrow_mut();
    let s = &mut *c.stream;
    let block = &mut c.block;
    loop {
        if c.ended {
            if s.avail_in == 0 {
                return Ok(None);
            }
            if !c.members {
                return Err(io::Error::other("Unexpected bytes after compressed data"));
            }
            // SAFETY: members is restricted to a successfully initialized gzip decoder.
            if unsafe { inflateReset(s) } != 0 {
                return Err(io::Error::other("Cannot reset gzip inflater"));
            }
            c.ended = false;
        }
        s.next_out = block.as_mut_ptr();
        s.avail_out = block.len() as u32;
        let before = s.avail_in;
        // SAFETY: input remains owned by Codec and the output slice is exclusive for this call.
        let status = {
            if c.decode {
                unsafe { inflate(s, 0) }
            } else {
                unsafe { deflate(s, if c.finish { 4 } else { 0 }) }
            }
        };
        s.next_out = std::ptr::null_mut();
        if s.avail_in > before || s.avail_out as usize > block.len() {
            return Err(io::Error::other("Z_STREAM_ERROR: invalid zlib extent"));
        }
        match status {
            1 => c.ended = true,
            0 | -5 => (),
            2 => return Err(io::Error::other("Z_NEED_DICT: Missing dictionary")),
            _ => {
                return Err(io::Error::other(format!(
                    "Invalid compressed data: {status}"
                )));
            }
        }
        if s.avail_out < block.len() as u32 {
            let used = block.len() - s.avail_out as usize;
            return Ok(Some(block[..used].to_vec()));
        }
        if c.ended || s.avail_in < before {
            continue;
        }
        if c.finish {
            return Err(io::Error::other("Incomplete compressed data"));
        }
        return Ok(None);
    }
}

#[test]
fn gzip_round_trip() -> io::Result<()> {
    fn convert(input: Vec<u8>, decode: bool) -> io::Result<Vec<u8>> {
        let codec = nativeCodec(31, decode, decode)?;
        nativePut(&codec, input, true)?;
        let mut result = Vec::new();
        while let Some(chunk) = nativeNext(&codec)? {
            result.extend(chunk)
        }
        Ok(result)
    }
    let original = vec![42; 131073];
    assert_eq!(convert(convert(original.clone(), false)?, true)?, original);
    Ok(())
}
