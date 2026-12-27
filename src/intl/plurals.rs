use crate::{
    intl_locale::*,
    intl_numbers::{NativeNumber, nativeNumber, render, render_range},
    intl_service::*,
};
#[derive(Clone)]
pub struct NativePlural(Rc<(Handle<PluralRules>, NativeNumber)>);
impl PartialEq for NativePlural {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativePluralLocale(i: &NativeIntl, l: &str) -> R<String> {
    let mut s = 0;
    let root = Handle::<Resource>::open(|| {
        Ok((
            call!("ures_openDirect",(C,C,S)->P,null(),c"plurals".as_ptr(),&mut s),
            s,
        ))
    })?;
    let all = Handle::<Resource>::open(|| {
        Ok((
            call!("ures_getByKey",(P,C,P,S)->P,root.ptr(),c"locales".as_ptr(),null_mut(),&mut s),
            s,
        ))
    })?;
    let mut id = nativeLocale(i, l)?;
    while !id.is_empty() {
        let key = c(&id)?;
        s = 0;
        let entry = Handle::<Resource>::open(|| {
            let p = call!("ures_getByKey",(P,C,P,S)->P,all.ptr(),key.as_ptr(),null_mut(),&mut s);
            Ok((p, s))
        });
        if s != 2 {
            let _entry = entry?;
            return nativeLocaleTag(i, &id);
        }

        id = read("uloc_getParent", &id)?;
    }
    Ok(l.into())
}
pub fn nativePlural(i: &NativeIntl, l: &str, kind: &str, spec: &str) -> R<NativePlural> {
    let id = c(l)?;
    let mut s = 0;
    let h = Handle::<PluralRules>::open(|| {
        Ok((
            call!("uplrules_openForType",(C,i32,S)->P,id.as_ptr(),(kind=="ordinal")as i32,&mut s),
            s,
        ))
    })?;
    Ok(NativePlural(Rc::new((h, nativeNumber(i, l, spec)?))))
}
fn select(h: &NativePlural, a: f64, b: Option<f64>) -> R<String> {
    if let Some(b) = b {
        let r = render_range(&h.0.1, a, b)?;
        wide(|p, n, s| {
            Ok(call!("uplrules_selectForRange",(P,P,B,i32,S)->i32,h.0.0.ptr(),r.ptr(),p,n,s))
        })
    } else {
        let r = render(&h.0.1, a)?;
        wide(|p, n, s| {
            Ok(call!("uplrules_selectFormatted",(P,P,B,i32,S)->i32,h.0.0.ptr(),r.ptr(),p,n,s))
        })
    }
}
pub fn nativeSelect(h: &NativePlural, a: f64) -> R<String> {
    select(h, a, None)
}
pub fn nativeSelectRange(h: &NativePlural, a: f64, b: f64) -> R<String> {
    select(h, a, Some(b))
}
