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
    let h = Handle::new(
        call!("ulistfmt_openForType",(C,i32,i32,S)->P,id.as_ptr(),kind,style(width),&mut s),
        s,
        "ulistfmt_close",
    )?;
    let data = items.iter().map(|v| u(v)).collect::<Vec<_>>();
    let ptrs = data.iter().map(|v| v.as_ptr()).collect::<Vec<_>>();
    let lengths = data.iter().map(|v| v.len() as i32).collect::<Vec<_>>();
    let r = result("ulistfmt")?;
    call!("ulistfmt_formatStringsToResult",(P,*const U,*const i32,i32,P,S)->(),h.0,ptrs.as_ptr(),lengths.as_ptr(),items.len()as i32,r.0,&mut s);
    ok(s)?;
    Format::simple(3, false).formatted("ulistfmt", &r)
}
