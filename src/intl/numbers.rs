use crate::{
    intl_parts::{Format, NativeParts, result},
    intl_service::*,
};
pub fn nativeCurrencyDigits(_: &NativeIntl, code: &str) -> R<i32> {
    let mut a = u(code);
    a.push(0);
    let mut s = 0;
    let n = call!("ucurr_getDefaultFractionDigits",(U,S)->i32,a.as_ptr(),&mut s);
    ok(s)?;
    Ok(n)
}
pub fn nativeUnitName(unit: &str) -> R<()> {
    let parts = unit.split("-per-").collect::<Vec<_>>();
    if parts.len() > 2 || parts.iter().any(|p| !crate::intl_values::UNITS.contains(p)) {
        return Err(bad());
    }
    Ok(())
}
#[derive(Clone)]
pub struct NativeNumber(Rc<(Handle, Handle)>);
impl PartialEq for NativeNumber {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeNumber(_: &NativeIntl, locale: &str, spec: &str) -> R<NativeNumber> {
    let l = c(locale)?;
    let sk = u(spec);
    let mut s = 0;
    let a = Handle::new(
        call!("unumf_openForSkeletonAndLocale",(U,i32,C,S)->P,sk.as_ptr(),sk.len()as i32,l.as_ptr(),&mut s),
        s,
        "unumf_close",
    )?;
    let b = Handle::new(
        call!("unumrf_openForSkeletonWithCollapseAndIdentityFallback",(U,i32,i32,i32,C,P,S)->P,sk.as_ptr(),sk.len()as i32,0,2,l.as_ptr(),null_mut(),&mut s),
        s,
        "unumrf_close",
    )?;
    Ok(NativeNumber(Rc::new((a, b))))
}
pub(crate) fn render(h: &NativeNumber, a: f64, b: Option<f64>) -> R<Handle> {
    let mut s = 0;
    let r = if let Some(b) = b {
        let r = result("unumrf")?;
        call!("unumrf_formatDoubleRange",(P,f64,f64,P,S)->(),h.0.1.0,a,b,r.0,&mut s);
        r
    } else {
        let r = result("unumf")?;
        call!("unumf_formatDouble",(P,f64,P,S)->(),h.0.0.0,a,r.0,&mut s);
        r
    };
    ok(s)?;
    Ok(r)
}
pub fn nativeRender(h: &NativeNumber, a: f64, unit: bool) -> R<NativeParts> {
    Format {
        category: 2,
        range: false,
        start: a,
        end: a,
        unit: unit.then_some(""),
    }
    .formatted("unumf", &render(h, a, None)?)
}
pub fn nativeRange(h: &NativeNumber, a: f64, b: f64, unit: bool) -> R<NativeParts> {
    Format {
        category: 2,
        range: true,
        start: a,
        end: b,
        unit: unit.then_some(""),
    }
    .formatted("unumrf", &render(h, a, Some(b))?)
}
pub fn nativeFormatNumber(h: &NativeNumber, a: f64) -> R<String> {
    let r = render(h, a, None)?;
    wide(|p, n, s| Ok(call!("unumf_resultToString",(P,B,i32,S)->i32,r.0,p,n,s)))
}
pub fn nativeFormatRange(h: &NativeNumber, a: f64, b: f64) -> R<String> {
    Ok(crate::intl_parts::nativePartsText(&nativeRange(
        h, a, b, false,
    )?))
}
pub fn nativeDecimal(i: &NativeIntl, l: &str, spec: &str, value: &str) -> R<NativeParts> {
    let h = nativeNumber(i, l, spec)?;
    let r = result("unumf")?;
    let mut s = 0;
    call!("unumf_formatDecimal",(P,C,i32,P,S)->(),h.0.0.0,value.as_ptr().cast(),value.len()as i32,r.0,&mut s);
    ok(s)?;
    Format {
        category: 2,
        range: false,
        start: if value.starts_with('-') { -1. } else { 1. },
        end: 0.,
        unit: Some(""),
    }
    .formatted("unumf", &r)
}
