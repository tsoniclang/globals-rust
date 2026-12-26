use crate::{intl_locale::*, intl_service::*, intl_tags::*};
#[derive(Clone)]
pub struct NativeCollator(Rc<Handle>);
impl PartialEq for NativeCollator {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeCollator(
    i: &NativeIntl,
    l: &str,
    usage: &str,
    co: Option<String>,
) -> R<NativeCollator> {
    let mut id = nativeLocale(i, l)?;
    if usage == "search" {
        id = nativeOverride(i, &id, "co", "search")?
    } else if let Some(v) = co {
        id = nativeOverride(i, &id, "co", &v)?
    }
    let l = c(&id)?;
    let mut s = 0;
    Ok(NativeCollator(Rc::new(Handle::new(
        call!("ucol_open",(C,S)->P,l.as_ptr(),&mut s),
        s,
        "ucol_close",
    )?)))
}
pub fn nativeAttributes(
    h: &NativeCollator,
    sensitivity: &str,
    n: Option<bool>,
    p: Option<bool>,
    first: Option<String>,
) -> R<()> {
    let mut s = 0;
    let strength = match sensitivity {
        "variant" => 2,
        "accent" => 1,
        _ => 0,
    };
    for (k, v) in [
        (5, Some(strength)),
        (3, Some(if sensitivity == "case" { 17 } else { 16 })),
        (4, Some(17)),
        (7, n.map(|v| if v { 17 } else { 16 })),
        (1, p.map(|v| if v { 20 } else { 21 })),
        (
            2,
            first.map(|v| match v.as_str() {
                "upper" => 25,
                "lower" => 24,
                _ => 16,
            }),
        ),
    ] {
        if let Some(v) = v {
            call!("ucol_setAttribute",(P,i32,i32,S)->(),h.0.0,k,v,&mut s);
            ok(s)?
        }
    }
    Ok(())
}
fn attr(h: &NativeCollator, k: i32) -> R<i32> {
    let mut s = 0;
    let v = call!("ucol_getAttribute",(P,i32,S)->i32,h.0.0,k,&mut s);
    ok(s)?;
    Ok(v)
}
pub fn nativeNumeric(h: &NativeCollator) -> R<bool> {
    Ok(attr(h, 7)? == 17)
}
pub fn nativePunctuation(h: &NativeCollator) -> R<bool> {
    Ok(attr(h, 1)? == 20)
}
pub fn nativeFirst(h: &NativeCollator) -> R<String> {
    Ok(match attr(h, 2)? {
        25 => "upper",
        24 => "lower",
        _ => "false",
    }
    .into())
}
pub fn nativeCollation(h: &NativeCollator) -> R<String> {
    let mut s = 0;
    let id = string(call!("ucol_getLocaleByType",(P,i32,S)->C,h.0.0,0,&mut s))?;
    ok(s)?;
    Ok(nativeKeyword(&crate::intl_icu::intl(), &id, "co")?
        .filter(|v| v != "search" && v != "standard")
        .unwrap_or("default".into()))
}
pub fn nativeCompare(h: &NativeCollator, a: &str, b: &str) -> R<i32> {
    let mut s = 0;
    let n = call!("ucol_strcollUTF8",(P,C,i32,C,i32,S)->i32,h.0.0,a.as_ptr().cast(),a.len()as i32,b.as_ptr().cast(),b.len()as i32,&mut s);
    ok(s)?;
    Ok(n)
}
