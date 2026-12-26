use brotli_decompressor::{BrotliDecompressStream, BrotliResult, BrotliState, StandardAlloc};
use std::{cell::RefCell, io, rc::Rc};
struct Decoder {
    state: BrotliState<StandardAlloc, StandardAlloc, StandardAlloc>,
    block: Vec<u8>,
    input: Vec<u8>,
    offset: usize,
    total: usize,
    finish: bool,
    ended: bool,
}
#[derive(Clone)]
pub struct NativeBrotli(Rc<RefCell<Decoder>>);
impl PartialEq for NativeBrotli {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeBrotli() -> NativeBrotli {
    let state = BrotliState::new_strict(
        StandardAlloc::default(),
        StandardAlloc::default(),
        StandardAlloc::default(),
    );
    NativeBrotli(Rc::new(RefCell::new(Decoder {
        state,
        block: vec![0; 65536],
        input: vec![],
        offset: 0,
        total: 0,
        finish: false,
        ended: false,
    })))
}
pub fn putBrotli(decoder: &NativeBrotli, data: Vec<u8>, finish: bool) -> io::Result<()> {
    let mut d = decoder.0.borrow_mut();
    if d.ended && !data.is_empty() {
        return Err(io::Error::other("Unexpected bytes after Brotli data"));
    }
    if d.offset != d.input.len() {
        return Err(io::Error::other("Unconsumed Brotli input"));
    }
    d.input = data;
    d.offset = 0;
    d.finish = finish;
    Ok(())
}
pub fn nextBrotli(decoder: &NativeBrotli) -> io::Result<Option<Vec<u8>>> {
    let d = &mut *decoder.0.borrow_mut();
    if d.ended {
        return Ok(None);
    }
    let mut input = d.input.len() - d.offset;
    let mut space = d.block.len();
    let mut used = 0;
    match BrotliDecompressStream(
        &mut input,
        &mut d.offset,
        &d.input,
        &mut space,
        &mut used,
        &mut d.block,
        &mut d.total,
        &mut d.state,
    ) {
        BrotliResult::ResultFailure => return Err(io::Error::other("Invalid Brotli data")),
        BrotliResult::ResultSuccess => {
            d.ended = true;
            if input != 0 {
                return Err(io::Error::other("Unexpected bytes after Brotli data"));
            }
        }
        BrotliResult::NeedsMoreInput if d.finish => {
            return Err(io::Error::other("Incomplete Brotli data"));
        }
        _ => (),
    }
    Ok((used > 0).then(|| d.block[..used].to_vec()))
}
