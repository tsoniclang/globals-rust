use crate::intl_service::*;
pub(crate) fn read(name: &str, locale: &str) -> R<String> {
    let l = c(locale)?;
    text(|p, n, s| Ok(call!(name,(C,A,i32,S)->i32,l.as_ptr(),p,n,s)))
}
pub fn nativeLocale(_: &NativeIntl, tag: &str) -> R<String> {
    let invalid = || std::io::Error::other("Invalid language tag");
    let first = tag.split('-').next().unwrap_or_default().len();
    if !(2..=8).contains(&first) || first == 4 {
        return Err(invalid());
    }
    let a = c(tag).map_err(|_| invalid())?;
    let mut parsed = 0;
    let id = text(|p, n, s| {
        Ok(call!("uloc_forLanguageTag",(C,A,i32,S,S)->i32,a.as_ptr(),p,n,&mut parsed,s))
    })?;
    if parsed as usize != tag.len() {
        return Err(invalid());
    }
    read("uloc_canonicalize", &id)
}
pub fn nativeLocaleTag(_: &NativeIntl, id: &str) -> R<String> {
    let l = c(id)?;
    text(|p, n, s| Ok(call!("uloc_toLanguageTag",(C,A,i32,i8,S)->i32,l.as_ptr(),p,n,1,s)))
}
pub fn nativeBase(i: &NativeIntl, l: &str) -> R<String> {
    nativeLocaleTag(i, &read("uloc_getBaseName", l)?)
}
pub fn nativeLanguage(_: &NativeIntl, l: &str) -> R<String> {
    let a = read("uloc_getLanguage", l)?;
    Ok(if a.is_empty() { "und".into() } else { a })
}
pub fn nativeScript(_: &NativeIntl, l: &str) -> R<Option<String>> {
    let a = read("uloc_getScript", l)?;
    Ok((!a.is_empty()).then_some(a))
}
pub fn nativeRegion(_: &NativeIntl, l: &str) -> R<Option<String>> {
    let a = read("uloc_getCountry", l)?;
    Ok((!a.is_empty()).then_some(a))
}
pub fn nativeLikely(i: &NativeIntl, l: &str, add: bool) -> R<String> {
    nativeLocaleTag(
        i,
        &read(
            if add {
                "uloc_addLikelySubtags"
            } else {
                "uloc_minimizeSubtags"
            },
            l,
        )?,
    )
}
pub fn nativeKeyword(_: &NativeIntl, l: &str, key: &str) -> R<Option<String>> {
    let mut s = 0;
    let id = Handle::new(
        call!("ulocale_openForLocaleID",(C,i32,S)->P,l.as_ptr().cast(),l.len()as i32,&mut s),
        s,
        "ulocale_close",
    )?;
    let v = text(|p, n, s| {
        let size = call!("ulocale_getUnicodeKeywordValue",(P,C,i32,A,i32,S)->i32,id.0,key.as_ptr().cast(),key.len()as i32,p,n,s);
        // ICU returns illegal argument for an absent keyword. s points at text's status.
        unsafe {
            if size == 0 && *s == 1 {
                *s = 0
            }
        }
        Ok(size)
    })?;
    Ok((!v.is_empty()).then_some(v))
}
