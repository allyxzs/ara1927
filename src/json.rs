//! Minimal JSON value, parser and serializer (no external crates).
use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self { Value::Arr(a) => Some(a), _ => None }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self, Value::Bool(true))
    }
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
    pub fn to_json_pretty(&self) -> String {
        // Demo/CLI output: pretty via re-indentation of compact form.
        let compact = self.to_json();
        let mut out = String::new();
        let mut depth = 0usize;
        let mut in_str = false;
        let mut esc = false;
        for c in compact.chars() {
            if in_str {
                out.push(c);
                if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; }
                continue;
            }
            match c {
                '"' => { in_str = true; out.push(c); }
                '{' | '[' => { depth += 1; out.push(c); out.push('\n'); out.push_str(&"  ".repeat(depth)); }
                '}' | ']' => { depth -= 1; out.push('\n'); out.push_str(&"  ".repeat(depth)); out.push(c); }
                ',' => { out.push(c); out.push('\n'); out.push_str(&"  ".repeat(depth)); }
                ':' => out.push_str(": "),
                _ => out.push(c),
            }
        }
        out
    }
    fn write(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    let _ = write!(out, "{}", *n as i64);
                } else {
                    let s = format!("{:.4}", n);
                    out.push_str(s.trim_end_matches('0').trim_end_matches('.'));
                }
            }
            Value::Str(s) => write_escaped(out, s),
            Value::Arr(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    v.write(out);
                }
                out.push(']');
            }
            Value::Obj(pairs) => {
                out.push('{');
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    write_escaped(out, k);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_escaped(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => { let _ = write!(out, "\\u{:04x}", c as u32); }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn s(v: &str) -> Value { Value::Str(v.to_string()) }
pub fn n(v: f64) -> Value { Value::Num(v) }

pub fn parse(text: &str) -> Result<Value, String> {
    let bytes: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let v = parse_value(&bytes, &mut pos)?;
    skip_ws(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err("trailing characters after JSON value".to_string());
    }
    Ok(v)
}

fn skip_ws(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() { *pos += 1; }
}

fn parse_value(b: &[char], pos: &mut usize) -> Result<Value, String> {
    skip_ws(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut pairs = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&'}') { *pos += 1; return Ok(Value::Obj(pairs)); }
            loop {
                let key = match parse_value(b, pos)? {
                    Value::Str(k) => k,
                    _ => return Err("object key must be a string".to_string()),
                };
                skip_ws(b, pos);
                if b.get(*pos) != Some(&':') { return Err("expected ':' in object".to_string()); }
                *pos += 1;
                let val = parse_value(b, pos)?;
                pairs.push((key, val));
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some('}') => { *pos += 1; break; }
                    _ => return Err("expected ',' or '}' in object".to_string()),
                }
            }
            Ok(Value::Obj(pairs))
        }
        Some('[') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&']') { *pos += 1; return Ok(Value::Arr(items)); }
            loop {
                items.push(parse_value(b, pos)?);
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some(']') => { *pos += 1; break; }
                    _ => return Err("expected ',' or ']' in array".to_string()),
                }
            }
            Ok(Value::Arr(items))
        }
        Some('"') => Ok(Value::Str(parse_string(b, pos)?)),
        Some('t') => { expect(b, pos, "true")?; Ok(Value::Bool(true)) }
        Some('f') => { expect(b, pos, "false")?; Ok(Value::Bool(false)) }
        Some('n') => { expect(b, pos, "null")?; Ok(Value::Null) }
        Some(_) => parse_number(b, pos),
        None => Err("unexpected end of JSON".to_string()),
    }
}

fn expect(b: &[char], pos: &mut usize, word: &str) -> Result<(), String> {
    for c in word.chars() {
        if b.get(*pos) != Some(&c) { return Err(format!("expected {}", word)); }
        *pos += 1;
    }
    Ok(())
}

fn parse_string(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // opening quote
    let mut out = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("unterminated string".to_string()),
            Some('"') => { *pos += 1; return Ok(out); }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('u') => {
                        let hex: String = b.iter().skip(*pos + 1).take(4).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        *pos += 4;
                    }
                    _ => return Err("bad escape in string".to_string()),
                }
                *pos += 1;
            }
            Some(c) => { out.push(*c); *pos += 1; }
        }
    }
}

fn parse_number(b: &[char], pos: &mut usize) -> Result<Value, String> {
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || "-+.eE".contains(b[*pos])) {
        *pos += 1;
    }
    if start == *pos {
        return Err("unexpected character in JSON".to_string());
    }
    let text: String = b[start..*pos].iter().collect();
    text.parse::<f64>().map(Value::Num).map_err(|_| format!("bad number {}", text))
}
