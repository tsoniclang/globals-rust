use crate::intl_service::*;
struct Part {
    kind: String,
    text: String,
    unit: Option<String>,
    source: Option<String>,
}
#[derive(Clone)]
pub struct NativeParts(Rc<Vec<Part>>);
impl PartialEq for NativeParts {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativePartsCount(h: &NativeParts) -> u32 {
    h.0.len() as u32
}
pub fn nativePartsText(h: &NativeParts) -> String {
    h.0.iter().map(|v| v.text.as_str()).collect()
}
pub fn nativeType(h: &NativeParts, i: u32) -> R<String> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.kind.clone())
}
pub fn nativeValue(h: &NativeParts, i: u32) -> R<String> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.text.clone())
}
pub fn nativeUnit(h: &NativeParts, i: u32) -> R<Option<String>> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.unit.clone())
}
pub fn nativeSource(h: &NativeParts, i: u32) -> R<Option<String>> {
    Ok(h.0.get(i as usize).ok_or_else(bad)?.source.clone())
}
pub(crate) fn result<K: Formatted>() -> R<Handle<K>> {
    let mut s = 0;
    Handle::open(|| Ok((call!(&format!("{}_openResult",K::PREFIX),(S)->P,&mut s), s)))
}
pub(crate) type Field = (i32, i32, i32, i32);
pub(crate) struct Format<'a> {
    pub category: i32,
    pub range: bool,
    pub start: f64,
    pub end: f64,
    pub unit: Option<&'a str>,
}
impl Format<'_> {
    pub fn simple(category: i32, range: bool) -> Self {
        Self {
            category,
            range,
            start: 0.,
            end: 0.,
            unit: None,
        }
    }
    fn name(&self, id: i32, side: i32) -> R<&'static str> {
        if id < 0 {
            return Ok("literal");
        }
        if self.category == 3 {
            return Ok(if id == 1 { "element" } else { "literal" });
        }
        if self.category == 1 {
            return DATES.get(id as usize).copied().ok_or_else(bad);
        }
        let n = if side == 1 { self.end } else { self.start };
        Ok(match id {
            0 if n.is_nan() => "nan",
            0 if n.is_infinite() => "infinity",
            10 if n.is_sign_negative() => "minusSign",
            10 => "plusSign",
            8 if self.unit.is_some() => "unit",
            _ => *NUMBERS.get(id as usize).ok_or_else(bad)?,
        })
    }
    pub fn split(&self, v: &[u16], fields: &[Field]) -> R<NativeParts> {
        let mut out = vec![];
        let mut at = 0;
        let end = length(v.len())?;
        while at < end {
            let (mut stop, mut id, mut side, mut width) = (end, -1, -1, i32::MAX);
            for &(cat, k, a, b) in fields {
                if cat != self.category && cat != if self.category == 1 { 4101 } else { 4098 } {
                    continue;
                }
                if a < 0 || b < a || b > end {
                    return Err(bad());
                }
                if a > at {
                    stop = stop.min(a)
                } else if b > at {
                    stop = stop.min(b);
                    if cat != self.category {
                        side = k
                    } else if b - a <= width {
                        id = k;
                        width = b - a
                    }
                }
            }
            let kind = self.name(id, side)?.into();
            let mut text = String::from_utf16_lossy(&v[at as usize..stop as usize]);
            // Normalize date separators after splitting at ICU's UTF-16 offsets.
            if self.category == 1 && id < 0 && text.contains('\u{202f}') {
                text = text.replace('\u{202f}', " ");
            }
            let source = self.range.then(|| {
                match side {
                    0 => "startRange",
                    1 => "endRange",
                    _ => "shared",
                }
                .into()
            });
            let unit = self
                .unit
                .filter(|s| !s.is_empty() && id >= 0)
                .map(str::to_owned);
            out.push(Part {
                kind,
                text,
                source,
                unit,
            });
            at = stop;
        }
        Ok(NativeParts(Rc::new(out)))
    }
    pub fn formatted<K: Formatted>(&self, r: &Handle<K>) -> R<NativeParts> {
        let mut s = 0;
        let value = call!(&format!("{}_resultAsValue", K::PREFIX),(P,S)->P,r.ptr(),&mut s);
        ok(s)?;
        if value.is_null() {
            return Err(bad());
        }
        let mut n = 0;
        let p = call!("ufmtval_getString",(P,S,S)->U,value,&mut n,&mut s);
        ok(s)?;
        if n < 0 || p.is_null() {
            return Err(bad());
        }
        // The immutable result retains the UTF-16 buffer throughout iteration.
        let v = unsafe { std::slice::from_raw_parts(p, n as usize) };
        let cur = Handle::<Position>::open(|| Ok((call!("ucfpos_open",(S)->P,&mut s), s)))?;
        let mut fields = vec![];
        while call!("ufmtval_nextPosition",(P,P,S)->i8,value,cur.ptr(),&mut s) != 0 {
            let cat = call!("ucfpos_getCategory",(P,S)->i32,cur.ptr(),&mut s);
            let id = call!("ucfpos_getField",(P,S)->i32,cur.ptr(),&mut s);
            let (mut a, mut b) = (0, 0);
            call!("ucfpos_getIndexes",(P,S,S,S)->(),cur.ptr(),&mut a,&mut b,&mut s);
            ok(s)?;
            fields.push((cat, id, a, b))
        }
        ok(s)?;
        self.split(v, &fields)
    }
}
const DATES: &[&str] = &[
    "era",
    "year",
    "month",
    "day",
    "hour",
    "hour",
    "minute",
    "second",
    "fractionalSecond",
    "weekday",
    "day",
    "weekday",
    "week",
    "week",
    "dayPeriod",
    "hour",
    "hour",
    "timeZoneName",
    "year",
    "weekday",
    "year",
    "day",
    "millisecond",
    "timeZoneName",
    "timeZoneName",
    "weekday",
    "month",
    "quarter",
    "quarter",
    "timeZoneName",
    "yearName",
    "timeZoneName",
    "timeZoneName",
    "timeZoneName",
    "relatedYear",
    "dayPeriod",
    "dayPeriod",
    "literal",
];
const NUMBERS: &[&str] = &[
    "integer",
    "fraction",
    "decimal",
    "exponentSeparator",
    "exponentMinusSign",
    "exponentInteger",
    "group",
    "currency",
    "percentSign",
    "permilleSign",
    "",
    "unit",
    "compact",
    "approximatelySign",
];

#[test]
fn invalid_field_extent() {
    let text = [65, 66];
    let format = Format::simple(1, false);
    for field in [(1, 1, -1, 1), (1, 1, 2, 1), (1, 1, 0, 3)] {
        assert!(format.split(&text, &[field]).is_err());
    }
}
