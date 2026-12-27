use crate::{intl_locale::nativeLocale, intl_service::*};
#[derive(Clone)]
pub struct NativeNames(Rc<(Handle<DisplayNames>, CString, i32)>);
impl PartialEq for NativeNames {
    fn eq(&self, b: &Self) -> bool {
        Rc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeNames(_: &NativeIntl, l: &str, width: &str, display: &str) -> R<NativeNames> {
    let id = c(l)?;
    let mut s = 0;
    let opts = [
        (display == "dialect") as i32,
        if width == "long" { 512 } else { 513 },
        769,
    ];
    let h = Handle::<DisplayNames>::open(|| {
        Ok((
            call!("uldn_openForContext",(C,*const i32,i32,S)->P,id.as_ptr(),opts.as_ptr(),3,&mut s),
            s,
        ))
    })?;
    Ok(NativeNames(Rc::new((h, id, style(width)))))
}
fn date_field(h: &NativeNames, code: &str) -> R<String> {
    let key = [
        "era",
        "year",
        "quarter",
        "month",
        "weekOfYear",
        "",
        "weekday",
        "",
        "",
        "day",
        "dayPeriod",
        "hour",
        "minute",
        "second",
        "",
        "timeZoneName",
    ]
    .iter()
    .position(|v| *v == code && !code.is_empty())
    .ok_or_else(bad)?;
    let mut s = 0;
    let g =
        Handle::<Patterns>::open(|| Ok((call!("udatpg_open",(C,S)->P,h.0.1.as_ptr(),&mut s), s)))?;
    wide(|p, n, s| {
        Ok(
            call!("udatpg_getFieldDisplayName",(P,i32,i32,B,i32,S)->i32,g.ptr(),key as i32,h.0.2,p,n,s),
        )
    })
}

fn display_id(kind: &str, code: &str) -> R<String> {
    Ok(match kind {
        "language" => nativeLocale(&crate::intl_icu::intl(), code)?,
        "calendar" => match code {
            "gregory" => "gregorian",
            "ethioaa" => "ethiopic-amete-alem",
            _ => code,
        }
        .into(),
        "currency" if code.len() == 3 && code.bytes().all(|b| b.is_ascii_alphabetic()) => {
            code.to_ascii_uppercase()
        }
        "region"
            if (code.len() == 2 && code.bytes().all(|b| b.is_ascii_alphabetic()))
                || (code.len() == 3 && code.bytes().all(|b| b.is_ascii_digit())) =>
        {
            code.to_ascii_uppercase()
        }
        "script" if code.len() == 4 && code.bytes().all(|b| b.is_ascii_alphabetic()) => {
            let mut v = code.to_ascii_lowercase();
            v[..1].make_ascii_uppercase();
            v
        }
        _ => return Err(bad()),
    })
}

pub fn nativeDisplay(h: &NativeNames, kind: &str, fallback: &str, code: &str) -> R<Option<String>> {
    if kind == "dateTimeField" {
        return date_field(h, code).map(Some);
    }
    let id = display_id(kind, code)?;
    let k = c(kind)?;
    let input = c(&id)?;
    let v = wide(|p, n, s| {
        let count = if matches!(kind, "calendar" | "currency") {
            call!("uldn_keyValueDisplayName",(P,C,C,B,i32,S)->i32,h.0.0.ptr(),k.as_ptr(),input.as_ptr(),p,n,s)
        } else {
            let op = match kind {
                "language" => "uldn_localeDisplayName",
                "region" => "uldn_regionDisplayName",
                _ => "uldn_scriptDisplayName",
            };
            call!(op,(P,C,B,i32,S)->i32,h.0.0.ptr(),input.as_ptr(),p,n,s)
        };
        // ICU reports a missing display name as illegal argument under NO_SUBSTITUTE.
        if *s == 1 || *s == 2 {
            *s = 0;
            return Ok(0);
        }
        Ok(count)
    })?;
    if v.is_empty() {
        Ok((fallback == "code").then(|| code.to_owned()))
    } else {
        Ok(Some(v))
    }
}
