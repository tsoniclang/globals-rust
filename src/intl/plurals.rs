use crate::{
    intl_locale::*,
    intl_numbers::{NativeNumber, nativeNumber, render},
    intl_service::*,
};
#[derive(Clone)]
pub struct NativePlural(Rc<(Handle, NativeNumber)>);
impl PartialEq for NativePlural {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativePluralLocale(i: &NativeIntl, l: &str) -> R<String> {
    let mut s = 0;
    let root = Handle::new(
        call!("ures_openDirect",(C,C,S)->P,null(),c"plurals".as_ptr(),&mut s),
        s,
        "ures_close",
    )?;
    let all = Handle::new(
        call!("ures_getByKey",(P,C,P,S)->P,root.0,c"locales".as_ptr(),null_mut(),&mut s),
        s,
        "ures_close",
    )?;
    let mut id = nativeLocale(i, l)?;
    while !id.is_empty() {
        let key = c(&id)?;
        s = 0;
        let p = call!("ures_getByKey",(P,C,P,S)->P,all.0,key.as_ptr(),null_mut(),&mut s);
        if !p.is_null() {
            let _h = Handle::new(p, s, "ures_close")?;
            return nativeLocaleTag(i, &id);
        }
        if s != 2 {
            ok(s)?
        }
        id = read("uloc_getParent", &id)?;
    }
    Ok(l.into())
}
pub fn nativePlural(i: &NativeIntl, l: &str, kind: &str, spec: &str) -> R<NativePlural> {
    let id = c(l)?;
    let mut s = 0;
    let h = Handle::new(
        call!("uplrules_openForType",(C,i32,S)->P,id.as_ptr(),(kind=="ordinal")as i32,&mut s),
        s,
        "uplrules_close",
    )?;
    Ok(NativePlural(Rc::new((h, nativeNumber(i, l, spec)?))))
}
fn select(h: &NativePlural, a: f64, b: Option<f64>) -> R<String> {
    let r = render(&h.0.1, a, b)?;
    let f = if b.is_some() {
        "uplrules_selectForRange"
    } else {
        "uplrules_selectFormatted"
    };
    wide(|p, n, s| Ok(call!(f,(P,P,B,i32,S)->i32,h.0.0.0,r.0,p,n,s)))
}
pub fn nativeSelect(h: &NativePlural, a: f64) -> R<String> {
    select(h, a, None)
}
pub fn nativeSelectRange(h: &NativePlural, a: f64, b: f64) -> R<String> {
    select(h, a, Some(b))
}
