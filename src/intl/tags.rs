use crate::{intl_locale::nativeLocale, intl_service::*};
pub fn nativeOverride(_: &NativeIntl, id: &str, key: &str, v: &str) -> R<String> {
    let b = Handle::<LocaleBuilder>::open(|| Ok((call!("ulocbld_open",()->P,), 0)))?;
    call!("ulocbld_setLocale",(P,C,i32)->(),b.ptr(),id.as_ptr().cast(),length(id.len())?);
    let value = v.as_ptr().cast();
    let len = length(v.len())?;
    match key {
        "Language" => call!("ulocbld_setLanguage",(P,C,i32)->(),b.ptr(),value,len),
        "Script" => call!("ulocbld_setScript",(P,C,i32)->(),b.ptr(),value,len),
        "Region" => call!("ulocbld_setRegion",(P,C,i32)->(),b.ptr(),value,len),
        _ => {
            call!("ulocbld_setUnicodeLocaleKeyword",(P,C,i32,C,i32)->(),b.ptr(),key.as_ptr().cast(),length(key.len())?,value,len)
        }
    }
    text(|p, n, s| Ok(call!("ulocbld_buildLocaleID",(P,A,i32,S)->i32,b.ptr(),p,n,s)))
}
pub fn nativeOptions(
    i: &NativeIntl,
    tag: &str,
    calendar: Option<String>,
    numbers: Option<String>,
    cycle: Option<String>,
) -> R<String> {
    let mut id = nativeLocale(i, tag)?;
    for (k, v) in [("ca", calendar), ("nu", numbers), ("hc", cycle)] {
        if let Some(v) = v {
            id = nativeOverride(i, &id, k, &v)?
        }
    }
    Ok(id)
}
pub fn nativeSystem(_: &NativeIntl, id: &str) -> R<String> {
    let l = c(id)?;
    let mut s = 0;
    let h =
        Handle::<NumberSystem>::open(|| Ok((call!("unumsys_open",(C,S)->P,l.as_ptr(),&mut s), s)))?;
    string(call!("unumsys_getName",(P)->C,h.ptr()))
}
