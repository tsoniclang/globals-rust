use std::{
    cell::RefCell,
    ffi::{c_char, c_void},
    io,
    rc::Rc,
};

// z_stream on the two LP64 hosts. zlib checks its size at initialization.
#[repr(C)]
struct Stream {
    input: *const u8,
    available: u32,
    total_in: u64,
    output: *mut u8,
    space: u32,
    total_out: u64,
    message: *const c_char,
    state: *mut c_void,
    allocate: *mut c_void,
    free: *mut c_void,
    opaque: *mut c_void,
    kind: i32,
    checksum: u64,
    reserved: u64,
}
#[cfg_attr(
    target_os = "linux",
    link(name = "libz.so.1", kind = "dylib", modifiers = "+verbatim")
)]
#[cfg_attr(target_os = "macos", link(name = "z"))]
unsafe extern "C" {
    fn zlibVersion() -> *const c_char;
    fn inflateInit2_(s: *mut Stream, window: i32, v: *const c_char, size: i32) -> i32;
    fn deflateInit2_(
        s: *mut Stream,
        level: i32,
        method: i32,
        window: i32,
        memory: i32,
        strategy: i32,
        v: *const c_char,
        size: i32,
    ) -> i32;
    fn inflate(s: *mut Stream, flush: i32) -> i32;
    fn deflate(s: *mut Stream, flush: i32) -> i32;
    fn inflateReset(s: *mut Stream) -> i32;
    fn inflateEnd(s: *mut Stream) -> i32;
    fn deflateEnd(s: *mut Stream) -> i32;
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
        unsafe {
            if self.decode {
                inflateEnd(&mut *self.stream);
            } else {
                deflateEnd(&mut *self.stream);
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
    // SAFETY: all fields are raw pointers or integers. Null allocator hooks select zlib defaults.
    let mut stream = Box::new(unsafe { std::mem::zeroed::<Stream>() });
    // SAFETY: the version pointer comes from this library and the boxed stream stays in place.
    let status = unsafe {
        if decompress {
            inflateInit2_(&mut *stream, window, zlibVersion(), size)
        } else {
            deflateInit2_(&mut *stream, -1, 8, window, 8, 0, zlibVersion(), size)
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
    if c.stream.available != 0 {
        return Err(io::Error::other("Unconsumed compressed input"));
    }
    c.stream.available = data.len().try_into().map_err(io::Error::other)?;
    c.input = data;
    c.finish = finish;
    c.stream.input = c.input.as_ptr();
    Ok(())
}
pub fn nativeNext(codec: &NativeCodec) -> io::Result<Option<Vec<u8>>> {
    let c = &mut *codec.0.borrow_mut();
    let s = &mut *c.stream;
    let block = &mut c.block;
    loop {
        if c.ended {
            if s.available == 0 {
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
        s.output = block.as_mut_ptr();
        s.space = block.len() as u32;
        let before = s.available;
        // SAFETY: input remains owned by Codec and the output slice is exclusive for this call.
        let status = unsafe {
            if c.decode {
                inflate(s, 0)
            } else {
                deflate(s, if c.finish { 4 } else { 0 })
            }
        };
        s.output = std::ptr::null_mut();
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
        if s.space < block.len() as u32 {
            let used = block.len() - s.space as usize;
            return Ok(Some(block[..used].to_vec()));
        }
        if c.ended || s.available < before {
            continue;
        }
        if c.finish {
            return Err(io::Error::other("Incomplete compressed data"));
        }
        return Ok(None);
    }
}
