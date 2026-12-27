use crate::{
    intl_parts::{Format, NativeParts, result},
    intl_service::*,
};
use std::cell::{RefCell, RefMut};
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

struct Formatter {
    number: Handle<NumberFormat>,
    range: Handle<RangeFormat>,
    number_result: RefCell<Option<Handle<SingleValue>>>,
    range_result: RefCell<Option<Handle<RangeValue>>>,
}

#[derive(Clone)]
pub struct NativeNumber(Rc<Formatter>);
impl PartialEq for NativeNumber {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeNumber(_: &NativeIntl, locale: &str, spec: &str) -> R<NativeNumber> {
    let l = c(locale)?;
    let sk = u(spec);
    let mut s = 0;
    let a = Handle::<NumberFormat>::open(|| {
        Ok((
            call!("unumf_openForSkeletonAndLocale",(U,i32,C,S)->P,sk.as_ptr(),length(sk.len())?,l.as_ptr(),&mut s),
            s,
        ))
    })?;
    let b = Handle::<RangeFormat>::open(|| {
        Ok((
            call!("unumrf_openForSkeletonWithCollapseAndIdentityFallback",(U,i32,i32,i32,C,P,S)->P,sk.as_ptr(),length(sk.len())?,0,2,l.as_ptr(),null_mut(),&mut s),
            s,
        ))
    })?;
    Ok(NativeNumber(Rc::new(Formatter {
        number: a,
        range: b,
        number_result: RefCell::default(),
        range_result: RefCell::default(),
    })))
}
// Keep each ICU result exclusively borrowed until the consumer has
// copied the text or field positions. No borrowed ICU data escapes.
fn output<K: Formatted>(slot: &RefCell<Option<Handle<K>>>) -> R<RefMut<'_, Handle<K>>> {
    let mut slot = slot.try_borrow_mut().map_err(|_| bad())?;
    if slot.is_none() {
        *slot = Some(result()?);
    }
    RefMut::filter_map(slot, Option::as_mut).map_err(|_| bad())
}
pub(crate) fn render(h: &NativeNumber, a: f64) -> R<RefMut<'_, Handle<SingleValue>>> {
    let mut s = 0;
    let r = output(&h.0.number_result)?;
    call!("unumf_formatDouble",(P,f64,P,S)->(),h.0.number.ptr(),a,r.ptr(),&mut s);
    ok(s)?;
    Ok(r)
}
pub(crate) fn render_range(h: &NativeNumber, a: f64, b: f64) -> R<RefMut<'_, Handle<RangeValue>>> {
    if a.is_nan() || b.is_nan() {
        return Err(std::io::Error::other(
            "ERR_INVALID_ARG_VALUE: NaN range endpoint",
        ));
    }
    let mut s = 0;
    let r = output(&h.0.range_result)?;
    call!("unumrf_formatDoubleRange",(P,f64,f64,P,S)->(),h.0.range.ptr(),a,b,r.ptr(),&mut s);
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
    .formatted(&*render(h, a)?)
}
pub fn nativeRange(h: &NativeNumber, a: f64, b: f64, unit: bool) -> R<NativeParts> {
    Format {
        category: 2,
        range: true,
        start: a,
        end: b,
        unit: unit.then_some(""),
    }
    .formatted(&*render_range(h, a, b)?)
}
pub fn nativeFormatNumber(h: &NativeNumber, a: f64) -> R<String> {
    let r = render(h, a)?;
    wide(|p, n, s| Ok(call!("unumf_resultToString",(P,B,i32,S)->i32,r.ptr(),p,n,s)))
}
pub fn nativeFormatRange(h: &NativeNumber, a: f64, b: f64) -> R<String> {
    Ok(crate::intl_parts::nativePartsText(&nativeRange(
        h, a, b, false,
    )?))
}
pub fn nativeDecimal(i: &NativeIntl, l: &str, spec: &str, value: &str) -> R<NativeParts> {
    let h = nativeNumber(i, l, spec)?;
    let r = result::<SingleValue>()?;
    let mut s = 0;
    call!("unumf_formatDecimal",(P,C,i32,P,S)->(),h.0.number.ptr(),value.as_ptr().cast(),length(value.len())?,r.ptr(),&mut s);
    ok(s)?;
    Format {
        category: 2,
        range: false,
        start: if value.starts_with('-') { -1. } else { 1. },
        end: 0.,
        unit: Some(""),
    }
    .formatted(&r)
}

#[test]
fn single_and_range_results_are_independent() -> R<()> {
    let h = nativeNumber(&crate::intl_icu::intl(), "en", "")?;
    let single = render(&h, 12.)?;
    assert!(render(&h, 2.).is_err());
    let _range = render_range(&h, 1., 3.)?;
    drop(single);
    assert_eq!(nativeFormatNumber(&h, 23.)?, "23");
    Ok(())
}
