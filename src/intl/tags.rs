use crate::{intl_locale::nativeLocale, intl_service::*};
pub fn nativeOverride(_: &NativeIntl, id: &str, key: &str, v: &str) -> R<String> {
    let b = Handle::new(call!("ulocbld_open",()->P,), 0, "ulocbld_close")?;
    call!("ulocbld_setLocale",(P,C,i32)->(),b.0,id.as_ptr().cast(),id.len()as i32);
    let value = v.as_ptr().cast();
    let len = v.len() as i32;
    match key {
        "Language" => call!("ulocbld_setLanguage",(P,C,i32)->(),b.0,value,len),
        "Script" => call!("ulocbld_setScript",(P,C,i32)->(),b.0,value,len),
        "Region" => call!("ulocbld_setRegion",(P,C,i32)->(),b.0,value,len),
        _ => call!("ulocbld_setUnicodeLocaleKeyword",(P,C,i32,C,i32)->(),b.0,key.as_ptr().cast(),key.len()as i32,value,len),
    }
    text(|p, n, s| Ok(call!("ulocbld_buildLocaleID",(P,A,i32,S)->i32,b.0,p,n,s)))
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
    let h = Handle::new(
        call!("unumsys_open",(C,S)->P,l.as_ptr(),&mut s),
        s,
        "unumsys_close",
    )?;
    string(call!("unumsys_getName",(P)->C,h.0))
}
