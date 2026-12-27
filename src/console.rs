use std::{
    cell::RefCell,
    collections::HashMap,
    io::{self, Result, Write},
    time::Instant,
};
#[derive(Default)]
struct State {
    depth: usize,
    counts: HashMap<String, u64>,
    times: HashMap<String, Instant>,
}
thread_local! {static STATE:RefCell<State>=RefCell::default();}
fn line(error: bool, text: &str) -> Result<()> {
    let pad = STATE.with_borrow(|s| "  ".repeat(s.depth));
    let message = format!("{pad}{}\n", text.replace('\n', &format!("\n{pad}")));
    if error {
        io::stderr().lock().write_all(message.as_bytes())
    } else {
        io::stdout().lock().write_all(message.as_bytes())
    }
}
pub fn nativeLog(text: &str) -> Result<()> {
    line(false, text)
}
pub fn nativeInfo(text: &str) -> Result<()> {
    nativeLog(text)
}
pub fn nativeDebug(text: &str) -> Result<()> {
    nativeLog(text)
}
pub fn nativeError(text: &str) -> Result<()> {
    line(true, text)
}
pub fn nativeWarn(text: &str) -> Result<()> {
    nativeError(text)
}
fn trace(s: &str) -> Result<()> {
    let stack = std::backtrace::Backtrace::force_capture().to_string();
    let mut message = String::from(s);
    for line in stack.lines() {
        // Only replace a frame number. Keep source locations and symbol paths.
        let frame = line.trim_start().split_once(": ").and_then(|(index, name)| {
            index.parse::<usize>().ok().map(|_| name)
        });
        message.push('\n');
        if let Some(name) = frame {
            message.push_str("    at ");
            message.push_str(name);
        } else {
            message.push_str(line);
        }
    }
    nativeError(&message)
}
pub fn nativeTrace(text: &str) -> Result<()> {
    trace(&format!("Trace: {text}"))
}
pub fn nativeTraceEmpty() -> Result<()> {
    trace("Trace")
}
pub fn nativeAssert(condition: bool) -> Result<()> {
    if condition {
        Ok(())
    } else {
        nativeError("Assertion failed")
    }
}
pub fn nativeAssertText(condition: bool, text: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        nativeError(&format!("Assertion failed: {text}"))
    }
}
pub fn nativeCountLabel(label: &str) -> Result<()> {
    let n = STATE.with_borrow_mut(|s| {
        let n = s.counts.entry(label.into()).or_default();
        *n += 1;
        *n
    });
    nativeLog(&format!("{label}: {n}"))
}
pub fn nativeCountResetLabel(label: &str) -> Result<()> {
    if STATE
        .with_borrow_mut(|s| s.counts.get_mut(label).map(|n| *n = 0))
        .is_none()
    {
        nativeError(&format!("Warning: Count for '{label}' does not exist"))?;
    }
    Ok(())
}
pub fn nativeTimeLabel(label: &str) -> Result<()> {
    if !STATE.with_borrow_mut(|s| {
        if s.times.contains_key(label) {
            return false;
        }
        s.times.insert(label.into(), Instant::now());
        true
    }) {
        nativeError(&format!(
            "Warning: Label '{label}' already exists for console.time()"
        ))?;
    }
    Ok(())
}
fn elapsed(label: &str, end: bool) -> Result<()> {
    let time = STATE.with_borrow_mut(|s| {
        if end {
            s.times.remove(label)
        } else {
            s.times.get(label).copied()
        }
    });
    if let Some(t) = time {
        let us = t.elapsed().as_micros();
        let frac = if us % 1000 == 0 {
            String::new()
        } else {
            format!(".{:03}", us % 1000)
        };
        nativeLog(&format!("{label}: {}{frac}ms", us / 1000))
    } else {
        let name = if end { "timeEnd" } else { "timeLog" };
        nativeError(&format!(
            "Warning: No such label '{label}' for console.{name}()"
        ))
    }
}
pub fn nativeTimeLogLabel(label: &str) -> Result<()> {
    elapsed(label, false)
}
pub fn nativeTimeEndLabel(label: &str) -> Result<()> {
    elapsed(label, true)
}
pub fn nativeTime() -> Result<()> {
    nativeTimeLabel("default")
}
pub fn nativeTimeLog() -> Result<()> {
    nativeTimeLogLabel("default")
}
pub fn nativeTimeEnd() -> Result<()> {
    nativeTimeEndLabel("default")
}
pub fn nativeCount() -> Result<()> {
    nativeCountLabel("default")
}
pub fn nativeCountReset() -> Result<()> {
    nativeCountResetLabel("default")
}
pub fn nativeGroupEmpty() {
    STATE.with_borrow_mut(|s| s.depth += 1)
}
pub fn nativeGroupCollapsedEmpty() {
    nativeGroupEmpty()
}
pub fn nativeGroup(text: &str) -> Result<()> {
    nativeLog(text)?;
    nativeGroupEmpty();
    Ok(())
}
pub fn nativeGroupCollapsed(text: &str) -> Result<()> {
    nativeGroup(text)
}
pub fn nativeGroupEnd() {
    STATE.with_borrow_mut(|s| s.depth = s.depth.saturating_sub(1))
}
pub fn nativeDir(text: &str) -> Result<()> {
    let q = if !text.contains(char::from(39)) {
        "'"
    } else if !text.contains('"') {
        "\""
    } else if !text.contains([char::from(96), '$']) {
        "\x60"
    } else {
        "'"
    };
    let shown = text
        .replace('\\', "\\\\")
        .replace(q, &format!("\\{q}"))
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    nativeLog(&format!("{q}{shown}{q}"))
}
