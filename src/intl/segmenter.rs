use crate::intl_service::*;
#[derive(Clone)]
pub struct NativeSegments(Rc<Vec<(String, u32, Option<bool>)>>);
impl PartialEq for NativeSegments {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeSegments(_: &NativeIntl, id: &str, kind: &str, text: &str) -> R<NativeSegments> {
    let mode = match kind {
        "grapheme" => 0,
        "word" => 1,
        _ => 3,
    };
    let l = c(id)?;
    let v = u(text);
    let mut s = 0;
    let b = Handle::<Breaks>::open(|| {
        Ok((
            call!("ubrk_open",(i32,C,U,i32,S)->P,mode,l.as_ptr(),v.as_ptr(),length(v.len())?,&mut s),
            s,
        ))
    })?;
    let mut start = 0;
    let mut out = vec![];
    loop {
        let end = call!("ubrk_next",(P)->i32,b.ptr());
        if end < 0 {
            break;
        }
        let word = if mode == 1 {
            Some(call!("ubrk_getRuleStatus",(P)->i32,b.ptr()) >= 100)
        } else {
            None
        };
        out.push((
            String::from_utf16_lossy(v.get(start..end as usize).ok_or_else(bad)?),
            start as u32,
            word,
        ));
        start = end as usize;
    }
    Ok(NativeSegments(Rc::new(out)))
}
pub fn nativeSegmentCount(h: &NativeSegments) -> u32 {
    h.0.len() as u32
}
pub fn nativeSegmentText(h: &NativeSegments, i: u32) -> R<String> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.0.clone())
}
pub fn nativeSegmentStart(h: &NativeSegments, i: u32) -> R<u32> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.1)
}
pub fn nativeSegmentWord(h: &NativeSegments, i: u32) -> R<Option<bool>> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.2)
}
