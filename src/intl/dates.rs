use crate::{
    intl_parts::{Format, NativeParts, result},
    intl_service::*,
};
struct Dates {
    single: Handle<DateFormat>,
    range: Handle<DateRange>,
    zone: String,
    cycle: Option<String>,
    locale: String,
}
#[derive(Clone)]
pub struct NativeDate(Rc<Dates>);
impl PartialEq for NativeDate {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
fn zone(z: Option<String>) -> R<String> {
    let input = u(&match z {
        Some(v) => v,
        None => wide(|p, n, s| Ok(call!("ucal_getDefaultTimeZone",(B,i32,S)->i32,p,n,s)))?,
    });
    let mut system = 0;
    let name = wide(|p, n, s| {
        Ok(
            call!("ucal_getCanonicalTimeZoneID",(U,i32,B,i32,*mut i8,S)->i32,input.as_ptr(),length(input.len())?,p,n,&mut system,s),
        )
    })?;
    if system == 0 {
        return Err(bad());
    }
    Ok(match name.as_str() {
        "Etc/UTC" | "Etc/GMT" => "UTC".into(),
        _ => name,
    })
}
fn cycle(pattern: &str) -> Option<String> {
    let mut quote = false;
    for a in pattern.chars() {
        if a == '\'' {
            quote = !quote
        }
        if !quote {
            return Some(
                match a {
                    'h' => "h12",
                    'H' => "h23",
                    'k' => "h24",
                    'K' => "h11",
                    _ => continue,
                }
                .into(),
            );
        }
    }
    None
}
fn best(id: C, spec: &str) -> R<Vec<u16>> {
    let mut s = 0;
    let h = Handle::<Patterns>::open(|| Ok((call!("udatpg_open",(C,S)->P,id,&mut s), s)))?;
    let a = u(spec);
    Ok(u(&wide(|p, n, s| {
        Ok(
            call!("udatpg_getBestPattern",(P,U,i32,B,i32,S)->i32,h.ptr(),a.as_ptr(),length(a.len())?,p,n,s),
        )
    })?))
}
fn dates(locale: &str, z: Option<String>, d: i32, t: i32, spec: &str) -> R<NativeDate> {
    let zone = zone(z)?;
    let tz = u(&zone);
    let id = c(locale)?;
    let (d, t, a) = if spec.is_empty() {
        (d, t, vec![])
    } else {
        (-2, -2, best(id.as_ptr(), spec)?)
    };
    let mut s = 0;
    let single = Handle::<DateFormat>::open(|| {
        Ok((
            call!("udat_open",(i32,i32,C,U,i32,U,i32,S)->P,t,d,id.as_ptr(),tz.as_ptr(),length(tz.len())?,a.as_ptr(),length(a.len())?,&mut s),
            s,
        ))
    })?;
    let pattern =
        wide(|p, n, s| Ok(call!("udat_toPattern",(P,i8,B,i32,S)->i32,single.ptr(),0,p,n,s)))?;
    let units = u(&pattern);
    let sk = u(&wide(|p, n, s| {
        Ok(
            call!("udatpg_getSkeleton",(P,U,i32,B,i32,S)->i32,null_mut(),units.as_ptr(),length(units.len())?,p,n,s),
        )
    })?);
    s = 0;
    let range = Handle::<DateRange>::open(|| {
        Ok((
            call!("udtitvfmt_open",(C,U,i32,U,i32,S)->P,id.as_ptr(),sk.as_ptr(),length(sk.len())?,tz.as_ptr(),length(tz.len())?,&mut s),
            s,
        ))
    })?;
    Ok(NativeDate(Rc::new(Dates {
        single,
        range,
        zone,
        cycle: cycle(&pattern),
        locale: locale.into(),
    })))
}
fn width(v: &str) -> i32 {
    match v {
        "full" => 0,
        "long" => 1,
        "medium" => 2,
        "short" => 3,
        _ => -1,
    }
}
pub fn nativeStyle(_: &NativeIntl, l: &str, z: Option<String>, d: &str, t: &str) -> R<NativeDate> {
    dates(l, z, width(d), width(t), "")
}
pub fn nativePattern(_: &NativeIntl, l: &str, z: Option<String>, spec: &str) -> R<NativeDate> {
    dates(l, z, -1, -1, spec)
}
pub fn nativeZone(h: &NativeDate) -> String {
    h.0.zone.clone()
}
pub fn nativeCycle(h: &NativeDate) -> Option<String> {
    h.0.cycle.clone()
}
pub fn nativeSystem(h: &NativeDate) -> R<String> {
    crate::intl_tags::nativeSystem(&crate::intl_icu::intl(), &h.0.locale)
}
pub fn nativeCalendar(h: &NativeDate) -> R<String> {
    let owner = call!("udat_getCalendar",(P)->P,h.0.single.ptr());
    if owner.is_null() {
        return Err(bad());
    }
    let mut s = 0;
    let name = call!("ucal_getType",(P,S)->C,owner,&mut s);
    ok(s)?;
    Ok(match string(name)?.as_str() {
        "gregorian" => "gregory",
        "ethiopic-amete-alem" => "ethioaa",
        x => x,
    }
    .into())
}
fn time(t: i64) -> R<f64> {
    if t.unsigned_abs() > 8640000000000000 {
        Err(bad())
    } else {
        Ok(t as f64)
    }
}
pub fn nativeFormat(h: &NativeDate, t: i64) -> R<NativeParts> {
    let mut s = 0;
    let it = Handle::<Positions>::open(|| Ok((call!("ufieldpositer_open",(S)->P,&mut s), s)))?;
    let v = time(t)?;
    let text = wide(|p, n, s| {
        Ok(call!("udat_formatForFields",(P,f64,B,i32,P,S)->i32,h.0.single.ptr(),v,p,n,it.ptr(),s))
    })?;
    let mut fields = vec![];
    loop {
        let (mut a, mut b) = (0, 0);
        let id = call!("ufieldpositer_next",(P,S,S)->i32,it.ptr(),&mut a,&mut b);
        if id < 0 {
            break;
        }
        fields.push((1, id, a, b))
    }
    Format::simple(1, false).split(&u(&text), &fields)
}
pub fn nativeRange(h: &NativeDate, a: i64, b: i64) -> R<NativeParts> {
    let r = result::<DateValue>()?;
    let mut s = 0;
    let (a, b) = (time(a)?, time(b)?);
    call!("udtitvfmt_formatToResult",(P,f64,f64,P,S)->(),h.0.range.ptr(),a,b,r.ptr(),&mut s);
    ok(s)?;
    Format::simple(1, true).formatted(&r)
}
