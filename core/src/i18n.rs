//! Translatable messages.
//!
//! The daemon's own texts are Vietnamese. A message that can reach the UI is
//! built with [`msg!`](crate::msg), which adds a stable code and the named
//! parameters, so the UI can show it in another language (`@<code>` entries in
//! `frontend/i18n.js`). The Vietnamese text stays as the fallback.
//!
//! Messages remain plain `String`s, so they pass through `Result<_, String>`
//! and the helper socket unchanged: `SEP text SEP {"code":…,"params":…} SEP`.
//! [`to_json`] unpacks them where they leave the daemon: a field `x` becomes
//! `"x": text` plus `"x_i18n": {"code": …, "params": {…}}`.

use serde::Serialize;
use serde_json::{json, Map, Value};

/// ASCII unit separator: never part of a message text.
const SEP: char = '\u{1f}';

/// `msg!("files.exists", "'{name}' đã tồn tại", name = n)`
///
/// Codes are part of the API: keep them stable and unique per text.
/// `node dev/check-i18n.mjs` checks that every code has a translation.
#[macro_export]
macro_rules! msg {
    ($code:literal, $text:literal $(, $name:ident = $val:expr)* $(,)?) => {
        $crate::i18n::pack($code, $text, &[$((stringify!($name), $val.to_string())),*])
    };
}

pub fn pack(code: &str, template: &str, params: &[(&str, String)]) -> String {
    let text = render(template, params).replace(SEP, " ");
    let params: Map<String, Value> = params.iter().map(|(k, v)| (k.to_string(), Value::from(v.as_str()))).collect();
    // serde_json escapes control characters, so SEP cannot occur in the JSON.
    let meta = json!({ "code": code, "params": params });
    format!("{SEP}{text}{SEP}{meta}{SEP}")
}

/// Fill `{name}` placeholders in one pass (values are never expanded again).
fn render(template: &str, params: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('}').unwrap_or(0);
        let value = params.iter().find(|(k, _)| rest.get(1..end) == Some(*k)).map(|(_, v)| v);
        match value {
            Some(v) => {
                out.push_str(v);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

struct Packed<'a> {
    before: &'a str,
    text: &'a str,
    meta: Value,
    after: &'a str,
}

fn unpack(s: &str) -> Option<Packed<'_>> {
    let (before, rest) = s.split_once(SEP)?;
    let (text, rest) = rest.split_once(SEP)?;
    let (meta, after) = rest.split_once(SEP)?;
    let meta: Value = serde_json::from_str(meta).ok()?;
    meta["code"].is_string().then_some(Packed { before, text, meta, after })
}

/// Serialise an API response, unpacking every message in it.
pub fn to_json<T: Serialize>(v: &T) -> Value {
    expand(serde_json::to_value(v).unwrap_or_default())
}

fn expand(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(expand).collect()),
        Value::Object(o) => {
            let mut out = Map::new();
            for (k, v) in o {
                if let Some(p) = v.as_str().and_then(unpack) {
                    // The code describes the whole string only if nothing was added around it.
                    if p.before.is_empty() && p.after.is_empty() {
                        out.insert(format!("{k}_i18n"), p.meta);
                    }
                    out.insert(k, Value::from(format!("{}{}{}", p.before, p.text, p.after)));
                    continue;
                }
                out.insert(k, expand(v));
            }
            Value::Object(out)
        }
        other => other,
    }
}

/// Log form of a line that may hold a message: `code key=value`, so the log
/// reads the same whatever the UI language is.
pub fn log_text(s: &str) -> String {
    let Some(p) = unpack(s) else { return s.to_string() };
    let mut out = format!("{}{}", p.before, p.meta["code"].as_str().unwrap_or_default());
    if let Some(params) = p.meta["params"].as_object() {
        for (k, v) in params {
            out.push_str(&format!(" {k}={}", v.as_str().unwrap_or_default()));
        }
    }
    out.push_str(p.after);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_into_sibling_field() {
        let m = crate::msg!("files.exists", "'{name}' đã tồn tại", name = "a{name}\u{1f}b");
        let v = to_json(&json!({ "error": m, "list": [{ "title": crate::msg!("x.y", "Xin chào") }], "n": 1 }));
        assert_eq!(v["error"], "'a{name} b' đã tồn tại");
        assert_eq!(v["error_i18n"]["code"], "files.exists");
        assert_eq!(v["error_i18n"]["params"]["name"], "a{name}\u{1f}b");
        assert_eq!(v["list"][0]["title"], "Xin chào");
        assert_eq!(v["list"][0]["title_i18n"]["code"], "x.y");
        assert_eq!(v["n"], 1);
    }

    #[test]
    fn leaves_other_strings_alone() {
        for s in ["plain", "\u{1f}", "\u{1f}a\u{1f}b\u{1f}", "\u{1f}a\u{1f}{}\u{1f}"] {
            let v = to_json(&json!({ "error": s }));
            assert_eq!(v, json!({ "error": s }));
        }
        assert_eq!(render("{a} {b} {", &[("a", "1".into())]), "1 {b} {");
    }

    #[test]
    fn logs_the_code() {
        let e = crate::msg!("sys.cmd_failed", "{prog} thất bại ({status})", prog = "mount", status = 1);
        assert_eq!(log_text(&format!("share config: {e}")), "share config: sys.cmd_failed prog=mount status=1");
        assert_eq!(log_text("plain"), "plain");
    }
}
