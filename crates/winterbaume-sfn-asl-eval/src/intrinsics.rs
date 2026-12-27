//! The `States.*` intrinsic functions of JSONPath states.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Map, Value};

use crate::functions;
use crate::jsonpath::{Scope, query};
use crate::runtime_error::{INTRINSIC_FAILURE, StateError};

/// Characters `States.Base64Encode`, `Base64Decode` and `Hash` take.
const MAX_TEXT: usize = 10_000;

#[derive(Debug, PartialEq)]
enum Expression {
    /// A string literal, with its escapes still in place.
    Text(String),
    Literal(Value),
    Path(String),
    Call(String, Vec<Expression>),
}

/// Evaluate a call such as `States.Format('{}', $.name)`.
pub fn evaluate(text: &str, dollar: &Value, scope: &Scope<'_>) -> Result<Value, StateError> {
    let fail = |why: String| {
        StateError::new(
            INTRINSIC_FAILURE,
            format!("The intrinsic function '{text}' failed: {why}"),
        )
    };
    let mut parser = Parser { rest: text.trim() };
    let expression = parser.expression().map_err(fail)?;
    if !parser.rest.is_empty() || !matches!(expression, Expression::Call(..)) {
        return Err(fail("it is not one function call".into()));
    }
    value_of(&expression, dollar, scope).map_err(fail)
}

struct Parser<'a> {
    rest: &'a str,
}

impl Parser<'_> {
    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn take(&mut self, length: usize) -> String {
        let (taken, rest) = self.rest.split_at(length);
        self.rest = rest;
        taken.to_string()
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip_space();
        match self.rest.strip_prefix(c) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn expression(&mut self) -> Result<Expression, String> {
        self.skip_space();
        if self.rest.starts_with('\'') {
            return self.text();
        }
        if self.rest.starts_with('$') {
            let length = path_length(self.rest);
            return Ok(Expression::Path(self.take(length).trim_end().to_string()));
        }
        let length = self
            .rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || "._-+".contains(c)))
            .unwrap_or(self.rest.len());
        let word = self.take(length);
        if self.rest.starts_with('(') {
            self.eat('(');
            let mut arguments = Vec::new();
            if !self.eat(')') {
                loop {
                    arguments.push(self.expression()?);
                    if self.eat(')') {
                        break;
                    }
                    if !self.eat(',') {
                        return Err("',' or ')' is missing".into());
                    }
                }
            }
            self.skip_space();
            return Ok(Expression::Call(word, arguments));
        }
        match serde_json::from_str(&word) {
            Ok(value @ (Value::Null | Value::Bool(_) | Value::Number(_))) => {
                Ok(Expression::Literal(value))
            }
            _ => Err(format!("'{word}' is not an argument")),
        }
    }

    fn text(&mut self) -> Result<Expression, String> {
        let mut escaped = false;
        for (at, c) in self.rest.char_indices().skip(1) {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '\'' => {
                    let literal = self.take(at + 1);
                    return Ok(Expression::Text(literal[1..at].to_string()));
                }
                _ => {}
            }
        }
        Err("a string is not closed".into())
    }
}

/// How far a path argument reaches: to the `,` or `)` outside its brackets.
fn path_length(text: &str) -> usize {
    let (mut depth, mut quote, mut escaped) = (0, None, false);
    for (at, c) in text.char_indices() {
        match (quote, c) {
            _ if escaped => escaped = false,
            (_, '\\') => escaped = true,
            (Some(q), _) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') if depth > 0 => quote = Some(c),
            (None, '[') => depth += 1,
            (None, ']') => depth -= 1,
            (None, ',' | ')') if depth == 0 => return at,
            _ => {}
        }
    }
    text.len()
}

fn unescape(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' {
            chars
                .next()
                .filter(|c| "'{}\\".contains(*c))
                .ok_or("a backslash escapes nothing")?
        } else {
            c
        });
    }
    Ok(out)
}

fn value_of(expression: &Expression, dollar: &Value, scope: &Scope<'_>) -> Result<Value, String> {
    match expression {
        Expression::Text(text) => unescape(text).map(Value::String),
        Expression::Literal(value) => Ok(value.clone()),
        Expression::Path(path) => query(path, dollar, scope),
        Expression::Call(name, arguments) => {
            // The braces of a literal template mean something only here.
            if name == "States.Format" {
                let (first, rest) = arguments.split_first().ok_or("it needs a template")?;
                let template = match first {
                    Expression::Text(text) => text.clone(),
                    other => text(&value_of(other, dollar, scope)?)?.to_string(),
                };
                let values = rest
                    .iter()
                    .map(|a| value_of(a, dollar, scope))
                    .collect::<Result<Vec<_>, _>>()?;
                return format(&template, &values).map(Value::String);
            }
            let values = arguments
                .iter()
                .map(|a| value_of(a, dollar, scope))
                .collect::<Result<Vec<_>, _>>()?;
            call(name, &values)
        }
    }
}

fn format(template: &str, values: &[Value]) -> Result<String, String> {
    let mut out = String::new();
    let mut values = values.iter();
    let mut chars = template.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(chars.next().ok_or("a backslash escapes nothing")?),
            '{' => {
                if chars.next() != Some('}') {
                    return Err("'{' must be followed by '}' or escaped".into());
                }
                match values.next().ok_or("it has more {} than arguments")? {
                    Value::String(s) => out.push_str(s),
                    Value::Array(_) | Value::Object(_) => {
                        return Err("arrays and objects cannot be formatted".into());
                    }
                    other => out.push_str(&other.to_string()),
                }
            }
            c => out.push(c),
        }
    }
    if values.next().is_some() {
        return Err("it has more arguments than {}".into());
    }
    Ok(out)
}

fn text(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .ok_or_else(|| format!("{value} is not a string"))
}

fn short_text(value: &Value) -> Result<&str, String> {
    text(value).and_then(|t| {
        if t.chars().count() > MAX_TEXT {
            Err(format!("the string is longer than {MAX_TEXT} characters"))
        } else {
            Ok(t)
        }
    })
}

fn array(value: &Value) -> Result<&Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{value} is not an array"))
}

fn object(value: &Value) -> Result<&Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{value} is not an object"))
}

fn integer(value: &Value) -> Result<i64, String> {
    value
        .as_i64()
        .or_else(|| {
            value
                .as_f64()
                .filter(|f| f.fract() == 0.0 && f.abs() < 9e15)
                .map(|f| f as i64)
        })
        .ok_or_else(|| format!("{value} is not an integer"))
}

fn merge(mut left: Map<String, Value>, right: &Map<String, Value>, deep: bool) -> Value {
    for (key, value) in right {
        let merged = match (left.remove(key), value) {
            (Some(Value::Object(l)), Value::Object(r)) if deep => merge(l, r, true),
            _ => value.clone(),
        };
        left.insert(key.clone(), merged);
    }
    Value::Object(left)
}

fn call(name: &str, arguments: &[Value]) -> Result<Value, String> {
    Ok(match (name, arguments) {
        ("States.StringToJson", [a]) => {
            serde_json::from_str(text(a)?).map_err(|e| format!("invalid JSON: {e}"))?
        }
        ("States.JsonToString", [a]) => a.to_string().into(),
        ("States.Array", items) => items.to_vec().into(),
        ("States.ArrayPartition", [a, size]) => functions::partition(array(a)?, integer(size)?)?,
        ("States.ArrayContains", [a, wanted]) => {
            array(a)?.iter().any(|item| same(item, wanted)).into()
        }
        ("States.ArrayRange", [first, last, step]) => {
            functions::range(integer(first)?, integer(last)?, integer(step)?)?.into()
        }
        ("States.ArrayGetItem", [a, index]) => usize::try_from(integer(index)?)
            .ok()
            .and_then(|i| array(a).ok()?.get(i).cloned())
            .ok_or("the array has no such item")?,
        ("States.ArrayLength", [a]) => array(a)?.len().into(),
        ("States.ArrayUnique", [a]) => {
            let mut unique: Vec<Value> = Vec::new();
            for item in array(a)? {
                if !unique.iter().any(|seen| same(seen, item)) {
                    unique.push(item.clone());
                }
            }
            unique.into()
        }
        ("States.Base64Encode", [a]) => BASE64.encode(short_text(a)?).into(),
        ("States.Base64Decode", [a]) => {
            let bytes = BASE64
                .decode(short_text(a)?)
                .map_err(|e| format!("invalid base64: {e}"))?;
            String::from_utf8(bytes)
                .map_err(|_| "the data is not UTF-8 text")?
                .into()
        }
        ("States.Hash", [data, algorithm]) => {
            if data.is_string() {
                short_text(data)?;
            }
            functions::hash(data, text(algorithm)?)?.into()
        }
        ("States.JsonMerge", [left, right, deep]) => merge(
            object(left)?.clone(),
            object(right)?,
            deep.as_bool()
                .ok_or("the third argument is not a boolean")?,
        ),
        ("States.MathRandom", [start, end, seed @ ..]) if seed.len() <= 1 => {
            let (start, end) = (integer(start)?, integer(end)?);
            if start >= end {
                return Err("the start must be less than the end".into());
            }
            let seed = seed.first().map(integer).transpose()?;
            let width = end.abs_diff(start) as f64;
            start
                .saturating_add((functions::random(seed) * width) as i64)
                .into()
        }
        ("States.MathAdd", [a, b]) => integer(a)?
            .checked_add(integer(b)?)
            .ok_or("the sum is out of range")?
            .into(),
        ("States.StringSplit", [a, delimiters]) => {
            let delimiters = text(delimiters)?;
            text(a)?
                .split(|c| delimiters.contains(c))
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .into()
        }
        ("States.UUID", []) => functions::uuid().into(),
        _ => {
            return Err(format!(
                "there is no function '{name}' with {} arguments",
                arguments.len()
            ));
        }
    })
}

/// Equality that does not tell `1` from `1.0`.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a == b || a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(text: &str, input: Value) -> Result<Value, StateError> {
        let (context, variables) = (json!({}), Map::new());
        let scope = Scope {
            input: &input,
            context: &context,
            variables: &variables,
        };
        evaluate(text, &input, &scope)
    }

    #[test]
    fn examples_of_the_specification() {
        let nine = json!({"a": [1, 2, 3, 4, 5, 6, 7, 8, 9], "n": 5});
        for (text, input, expected) in [
            (
                "States.Format('Your name is {}, we are in the year {}', $.name, 2020)",
                json!({"name": "Foo"}),
                json!("Your name is Foo, we are in the year 2020"),
            ),
            (
                r"States.Format('Welcome to {} {}\'s \{list\}.', $.f, $.l)",
                json!({"f": "A", "l": "B"}),
                json!("Welcome to A B's {list}."),
            ),
            (
                "States.StringToJson($.s)",
                json!({"s": "{\"number\": 20}"}),
                json!({"number": 20}),
            ),
            (
                "States.JsonToString($.j)",
                json!({"j": {"name": "Foo", "year": 2020}}),
                json!("{\"name\":\"Foo\",\"year\":2020}"),
            ),
            (
                "States.Array('Foo', 2020, $.j, null)",
                json!({"j": {"r": "a"}}),
                json!(["Foo", 2020, {"r": "a"}, null]),
            ),
            ("States.Array()", json!({}), json!([])),
            (
                "States.ArrayPartition($.a,4)",
                nine.clone(),
                json!([[1, 2, 3, 4], [5, 6, 7, 8], [9]]),
            ),
            ("States.ArrayContains($.a, $.n)", nine.clone(), json!(true)),
            (
                "States.ArrayRange(1, 9, 2)",
                json!({}),
                json!([1, 3, 5, 7, 9]),
            ),
            ("States.ArrayRange(3, 1, -1)", json!({}), json!([3, 2, 1])),
            ("States.ArrayGetItem($.a, $.n)", nine.clone(), json!(6)),
            ("States.ArrayLength($.a)", nine, json!(9)),
            (
                "States.ArrayUnique($.a)",
                json!({"a": [1, 2, 3, 3, 3, 4]}),
                json!([1, 2, 3, 4]),
            ),
            (
                "States.Base64Encode('Data to encode')",
                json!({}),
                json!("RGF0YSB0byBlbmNvZGU="),
            ),
            (
                "States.Base64Decode('RGF0YSB0byBlbmNvZGU=')",
                json!({}),
                json!("Data to encode"),
            ),
            (
                "States.JsonMerge($.x, $.y, false)",
                json!({"x": {"a": {"a1": 1}, "b": 2}, "y": {"a": {"a3": 1}, "c": 3}}),
                json!({"a": {"a3": 1}, "b": 2, "c": 3}),
            ),
            (
                "States.JsonMerge($.x, $.y, true)",
                json!({"x": {"a": {"a1": 1}, "b": 2}, "y": {"a": {"a3": 1}, "c": 3}}),
                json!({"a": {"a1": 1, "a3": 1}, "b": 2, "c": 3}),
            ),
            ("States.MathAdd(111, -1)", json!({}), json!(110)),
            (
                "States.StringSplit('1,2,3', ',')",
                json!({}),
                json!(["1", "2", "3"]),
            ),
            (
                "States.Format('{}', States.JsonToString($['a,b)']))",
                json!({"a,b)": [1]}),
                json!("[1]"),
            ),
        ] {
            assert_eq!(run(text, input).unwrap(), expected, "{text}");
        }
    }

    #[test]
    fn hashes_and_random_values() {
        assert_eq!(
            run("States.Hash('abc', 'SHA-1')", json!({})).unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            run("States.Hash('abc', 'MD5')", json!({})).unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        let seeded = || run("States.MathRandom(1, 999, 42)", json!({})).unwrap();
        assert_eq!(seeded(), seeded());
        assert!((1..999).contains(&seeded().as_i64().unwrap()));
        assert_eq!(
            run("States.UUID()", json!({}))
                .unwrap()
                .as_str()
                .unwrap()
                .len(),
            36
        );
    }

    #[test]
    fn failures_have_the_intrinsic_error_name() {
        for text in [
            "States.Nope()",
            "States.Format('{}')",
            "States.Format('x', 1)",
            "States.Format('{}', $.o)",
            "States.ArrayRange(1, 5000, 1)",
            "States.ArrayRange(1, 5, 0)",
            "States.ArrayPartition($.a, 0)",
            "States.ArrayGetItem($.a, 7)",
            "States.StringToJson('{')",
            "States.MathAdd(1.5, 1)",
            "States.Array($.gone)",
            "States.Array('open)",
            "States.Array(1",
            "'just text'",
        ] {
            let error = run(text, json!({"a": [1], "o": {}})).unwrap_err();
            assert_eq!(error.name(), INTRINSIC_FAILURE, "{text}");
        }
    }
}
