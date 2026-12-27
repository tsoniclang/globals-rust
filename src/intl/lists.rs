use crate::{intl_parts::*, intl_service::*};
pub fn nativeList(
    _: &NativeIntl,
    l: &str,
    kind: &str,
    width: &str,
    items: &[tsonic_runtime::Text],
) -> R<NativeParts> {
    let id = c(l)?;
    let mut s = 0;
    let kind = match kind {
        "conjunction" => 0,
        "disjunction" => 1,
        _ => 2,
    };
    let h = Handle::<ListFormat>::open(|| {
        Ok((
            call!("ulistfmt_openForType",(C,i32,i32,S)->P,id.as_ptr(),kind,style(width),&mut s),
            s,
        ))
    })?;
    let data = items.iter().map(|v| u(v)).collect::<Vec<_>>();
    let ptrs = data.iter().map(|v| v.as_ptr()).collect::<Vec<_>>();
    let lengths = data
        .iter()
        .map(|v| length(v.len()))
        .collect::<R<Vec<_>>>()?;
    let r = result::<ListValue>()?;
    call!("ulistfmt_formatStringsToResult",(P,*const U,*const i32,i32,P,S)->(),h.ptr(),ptrs.as_ptr(),lengths.as_ptr(),length(items.len())?,r.ptr(),&mut s);
    ok(s)?;
    Format::simple(3, false).formatted(&r)
}
