use crate::{intl_locale::*, intl_service::*};
pub fn nativeGetCanonicalLocales(i: &NativeIntl, tags: &[tsonic_runtime::Text]) -> R<Vec<String>> {
    let mut out = vec![];
    for tag in tags {
        let s = nativeLocaleTag(i, &nativeLocale(i, tag)?)?;
        if !out.contains(&s) {
            out.push(s)
        }
    }
    Ok(out)
}
pub fn nativeSelected(i: &NativeIntl, tags: &[tsonic_runtime::Text]) -> R<String> {
    let n = call!("uloc_countAvailable",()->i32,);
    for tag in nativeGetCanonicalLocales(i, tags)? {
        let id = nativeLocale(i, &tag)?;
        let language = read("uloc_getLanguage", &id)?;
        if !language.is_empty() {
            for j in 0..n {
                if string(call!("uloc_getAvailable",(i32)->C,j))? == language {
                    return nativeBase(i, &id);
                }
            }
        }
    }
    nativeLocaleTag(i, &string(call!("uloc_getDefault",()->C,))?)
}
pub fn nativeSupportedValuesOf(_: &NativeIntl, key: &str) -> R<Vec<String>> {
    if key == "unit" {
        return Ok(UNITS.iter().map(|v| v.to_string()).collect());
    }
    let mut s = 0;
    let list = Handle::<Enumeration>::open(|| {
        let p = match key {
            "calendar" => {
                call!("ucal_getKeywordValuesForLocale",(C,C,i8,S)->P,c"calendar".as_ptr(),c"und".as_ptr(),0,&mut s)
            }
            "collation" => call!("ucol_getKeywordValues",(C,S)->P,c"collation".as_ptr(),&mut s),
            "currency" => call!("ucurr_openISOCurrencies",(i32,S)->P,i32::MAX,&mut s),
            "numberingSystem" => call!("unumsys_openAvailableNames",(S)->P,&mut s),
            "timeZone" => {
                call!("ucal_openTimeZoneIDEnumeration",(i32,C,S,S)->P,2,null(),null_mut(),&mut s)
            }
            _ => return Err(bad()),
        };
        Ok((p, s))
    })?;
    let mut out = vec![];
    loop {
        let mut len = 0;
        let item = call!("uenum_next",(P,S,S)->C,list.ptr(),&mut len,&mut s);
        ok(s)?;
        if item.is_null() {
            break;
        }
        let mut name = string(item)?;
        if key == "numberingSystem" {
            let h = Handle::<NumberSystem>::open(|| {
                Ok((call!("unumsys_openByName",(C,S)->P,item,&mut s), s))
            })?;
            if call!("unumsys_isAlgorithmic",(P)->i8,h.ptr()) != 0 {
                continue;
            }
        }
        if matches!(key, "calendar" | "collation") {
            if matches!(name.as_str(), "search" | "standard") {
                continue;
            }
            let k = c(key)?;
            let v = call!("uloc_toUnicodeLocaleType",(C,C)->C,k.as_ptr(),item);
            if v.is_null() {
                continue;
            }
            name = string(v)?;
        }
        out.push(name)
    }
    out.sort();
    out.dedup();
    Ok(out)
}
pub(crate) const UNITS: &[&str] = &[
    "acre",
    "bit",
    "byte",
    "celsius",
    "centimeter",
    "day",
    "degree",
    "fahrenheit",
    "fluid-ounce",
    "foot",
    "gallon",
    "gigabit",
    "gigabyte",
    "gram",
    "hectare",
    "hour",
    "inch",
    "kilobit",
    "kilobyte",
    "kilogram",
    "kilometer",
    "liter",
    "megabit",
    "megabyte",
    "meter",
    "microsecond",
    "mile",
    "mile-scandinavian",
    "milliliter",
    "millimeter",
    "millisecond",
    "minute",
    "month",
    "nanosecond",
    "ounce",
    "percent",
    "petabyte",
    "pound",
    "second",
    "stone",
    "terabit",
    "terabyte",
    "week",
    "yard",
    "year",
];
