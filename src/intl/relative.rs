use crate::{intl_parts::*, intl_service::*};
#[derive(Clone)]
pub struct NativeRelative(Rc<Handle<Relative>>);
impl PartialEq for NativeRelative {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeRelative(_: &NativeIntl, l: &str, width: &str) -> R<NativeRelative> {
    let id = c(l)?;
    let mut s = 0;
    Ok(NativeRelative(Rc::new(Handle::<Relative>::open(|| {
        Ok((
            call!("ureldatefmt_open",(C,P,i32,i32,S)->P,id.as_ptr(),null_mut(),style(width),256,&mut s),
            s,
        ))
    })?)))
}
pub fn nativeRender(h: &NativeRelative, numeric: &str, v: f64, unit: &str) -> R<NativeParts> {
    if !v.is_finite() {
        return Err(bad());
    }
    let k = [
        "year", "quarter", "month", "week", "day", "hour", "minute", "second",
    ]
    .iter()
    .position(|s| *s == unit)
    .ok_or_else(bad)?;
    let op = if numeric == "always" {
        "ureldatefmt_formatNumericToResult"
    } else {
        "ureldatefmt_formatToResult"
    };
    let r = result::<RelativeValue>()?;
    let mut s = 0;
    call!(op,(P,f64,i32,P,S)->(),h.0.ptr(),v,k as i32,r.ptr(),&mut s);
    ok(s)?;
    Format {
        category: 2,
        range: false,
        start: v,
        end: v,
        unit: Some(unit),
    }
    .formatted(&r)
}
