//! Paths, Reference Paths and Payload Templates of JSONPath states.
//!
//! The paths AWS accepts are not RFC 9535: a dot name may contain nearly any
//! character ( `$.delivery-partner` ) and backslash escapes.  Paths are
//! therefore split into segments here.  Those made of names and indexes
//! only, which includes every Reference Path, are applied here too; the rest
//! ( wildcards, slices, unions, filters, descent ) are rewritten in bracket
//! notation and applied by `jsonpath-rust`.

use jsonpath_rust::JsonPath as _;
use serde_json::{Map, Value};

use crate::intrinsics;
use crate::runtime_error::{PARAMETER_PATH_FAILURE, RESULT_PATH_MATCH_FAILURE, StateError};

/// What paths and expressions of a state can refer to.
#[derive(Debug, Clone, Copy)]
pub struct Scope<'a> {
    /// The state input.
    pub input: &'a Value,
    /// The Context Object.
    pub context: &'a Value,
    pub variables: &'a Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    Name(String),
    Index(i64),
    /// Anything that can select other than exactly one node.
    Other(String),
}

/// Split the part of a path after its root.
fn segments(path: &str) -> Result<Vec<Segment>, String> {
    let mut out = Vec::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                let descent = chars.next_if_eq(&'.').is_some();
                if descent {
                    out.push(Segment::Other("..".into()));
                    if chars.peek() == Some(&'[') {
                        continue;
                    }
                }
                if chars.next_if_eq(&'*').is_some() {
                    out.push(Segment::Other("[*]".into()));
                    continue;
                }
                let mut name = String::new();
                while let Some(&c) = chars.peek() {
                    match c {
                        '.' | '[' => break,
                        '\\' => {
                            chars.next();
                            name.push(chars.next().ok_or("it ends in a backslash")?);
                        }
                        _ => {
                            chars.next();
                            name.push(c);
                        }
                    }
                }
                if name.is_empty() {
                    return Err("a name is empty".into());
                }
                out.push(Segment::Name(name));
            }
            '[' => {
                let mut inner = String::new();
                let mut depth = 1;
                let mut quote = None;
                loop {
                    let c = chars.next().ok_or("a bracket is not closed")?;
                    match (quote, c) {
                        (Some(_), '\\') => {
                            inner.push(c);
                            inner.push(chars.next().ok_or("a bracket is not closed")?);
                            continue;
                        }
                        (Some(q), _) if q == c => quote = None,
                        (Some(_), _) => {}
                        (None, '\'' | '"') => quote = Some(c),
                        (None, '[') => depth += 1,
                        (None, ']') => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    inner.push(c);
                }
                let inner = inner.trim();
                out.push(if let Ok(index) = inner.parse() {
                    Segment::Index(index)
                } else if let Some(name) = quoted_name(inner) {
                    Segment::Name(name)
                } else {
                    Segment::Other(format!("[{inner}]"))
                });
            }
            c => return Err(format!("'{c}' is unexpected")),
        }
    }
    Ok(out)
}

/// The name in `'name'` or `"name"`; `None` for anything else, such as a
/// union of names.
fn quoted_name(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let quote = chars.next().filter(|c| matches!(c, '\'' | '"'))?;
    let mut name = String::new();
    loop {
        match chars.next()? {
            '\\' => name.push(chars.next()?),
            c if c == quote => return chars.next().is_none().then_some(name),
            c => name.push(c),
        }
    }
}

fn index_of(index: i64, length: usize) -> Option<usize> {
    if index < 0 {
        length.checked_sub(usize::try_from(index.unsigned_abs()).ok()?)
    } else {
        usize::try_from(index).ok()
    }
}

/// The dot names of the paths in a filter in bracket notation, since
/// `jsonpath-rust` refuses those with a hyphen, for one.
fn bracketed(filter: &str) -> String {
    let mut out = String::new();
    let mut chars = filter.chars().peekable();
    let mut quote = None;
    while let Some(c) = chars.next() {
        if quote.is_some() {
            out.push(c);
            if c == '\\' {
                out.extend(chars.next());
            } else if quote == Some(c) {
                quote = None;
            }
            continue;
        }
        // Everything a name can follow ends in one of these here.
        if c != '.' || !out.ends_with(['@', '$', ']']) {
            if matches!(c, '\'' | '"') {
                quote = Some(c);
            }
            out.push(c);
            continue;
        }
        let descent = chars.next_if_eq(&'.').is_some();
        let mut name = String::new();
        while let Some(c) =
            chars.next_if(|c| !c.is_whitespace() && !".[]()=!<>&|,*'\"".contains(*c))
        {
            if c == '\\' {
                name.extend(chars.next());
            } else {
                name.push(c);
            }
        }
        let dots = if descent { ".." } else { "." };
        if name.is_empty() || chars.peek() == Some(&'(') {
            out.push_str(dots);
            out.push_str(&name);
        } else {
            if descent {
                out.push_str(dots);
            }
            out.push_str(&bracket(&name));
        }
    }
    out
}

/// A name in bracket notation.
fn bracket(name: &str) -> String {
    format!("['{}']", name.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Why a path gives nothing.
enum Miss {
    /// It can be applied, but there is nothing where it points.
    Absent(String),
    /// It is not a path.
    Invalid(String),
}

impl From<&str> for Miss {
    fn from(why: &str) -> Self {
        Miss::Invalid(why.into())
    }
}

impl From<String> for Miss {
    fn from(why: String) -> Self {
        Miss::Invalid(why)
    }
}

/// Split a path into the value it starts from and the rest.
fn root<'a, 'p>(
    path: &'p str,
    dollar: &'a Value,
    scope: &Scope<'a>,
) -> Result<(&'a Value, &'p str), Miss> {
    let rest = path.strip_prefix('$').ok_or("it does not begin with '$'")?;
    if let Some(rest) = rest.strip_prefix('$') {
        return Ok((scope.context, rest));
    }
    if rest.is_empty() || rest.starts_with(['.', '[']) {
        return Ok((dollar, rest));
    }
    let end = rest.find(['.', '[']).unwrap_or(rest.len());
    let (name, rest) = rest.split_at(end);
    let value = scope
        .variables
        .get(name)
        .ok_or_else(|| Miss::Absent(format!("the variable '{name}' has no value")))?;
    Ok((value, rest))
}

/// Apply a path.  `dollar` is what `$` stands for.
///
/// A path that can select several nodes gives an array of those it selects;
/// any other path gives the one node it names, or an error.
pub fn query(path: &str, dollar: &Value, scope: &Scope<'_>) -> Result<Value, String> {
    find(path, dollar, scope).map_err(|(Miss::Absent(why) | Miss::Invalid(why))| {
        format!("The path '{path}' cannot be applied: {why}")
    })
}

/// Whether there is anything where a path points; an error when it is not a
/// path.
pub fn is_present(path: &str, dollar: &Value, scope: &Scope<'_>) -> Result<bool, String> {
    match find(path, dollar, scope) {
        Ok(_) => Ok(true),
        Err(Miss::Absent(_)) => Ok(false),
        Err(Miss::Invalid(why)) => Err(format!("The path '{path}' cannot be applied: {why}")),
    }
}

fn find(path: &str, dollar: &Value, scope: &Scope<'_>) -> Result<Value, Miss> {
    let (start, rest) = root(path, dollar, scope)?;
    let segments = segments(rest)?;
    if segments.iter().any(|s| matches!(s, Segment::Other(_))) {
        let mut standard = String::from("$");
        for segment in &segments {
            match segment {
                Segment::Name(name) => standard.push_str(&bracket(name)),
                Segment::Index(index) => standard.push_str(&format!("[{index}]")),
                Segment::Other(text) if text.starts_with("[?") => {
                    standard.push_str(&bracketed(text));
                }
                Segment::Other(text) => standard.push_str(text),
            }
        }
        return start
            .query(&standard)
            .map(|found| Value::Array(found.into_iter().cloned().collect()))
            .map_err(|e| Miss::Invalid(e.to_string()));
    }
    let mut node = start;
    for segment in &segments {
        node = match (segment, node) {
            (Segment::Name(name), Value::Object(object)) => object.get(name),
            (Segment::Index(index), Value::Array(items)) => {
                index_of(*index, items.len()).and_then(|i| items.get(i))
            }
            _ => None,
        }
        .ok_or_else(|| Miss::Absent("it selects nothing in the input".into()))?;
    }
    Ok(node.clone())
}

/// Put `result` where the Reference Path `path` says, in a copy of `input`.
pub fn insert(path: &str, input: &Value, result: Value) -> Result<Value, StateError> {
    let fail = |why: &str| {
        StateError::new(
            RESULT_PATH_MATCH_FAILURE,
            format!("Unable to apply step \"{path}\" to the state input: {why}"),
        )
    };
    let rest = path
        .strip_prefix('$')
        .filter(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
        .ok_or_else(|| fail("it is not a Reference Path"))?;
    let segments = segments(rest).map_err(|why| fail(&why))?;
    let mut output = input.clone();
    let mut node = &mut output;
    for segment in &segments {
        node = match (segment, node) {
            (Segment::Name(name), Value::Object(object)) => {
                object.entry(name.clone()).or_insert(Value::Null)
            }
            // A field made on the way, or a null, becomes an object.
            (Segment::Name(name), node @ Value::Null) => {
                *node = Value::Object(Map::new());
                node.as_object_mut()
                    .expect("it was just made an object")
                    .entry(name.clone())
                    .or_insert(Value::Null)
            }
            (Segment::Index(index), Value::Array(items)) => {
                let length = items.len();
                index_of(*index, length)
                    .and_then(|i| items.get_mut(i))
                    .ok_or_else(|| fail("the array is too short"))?
            }
            (Segment::Other(_), _) => return Err(fail("it is not a Reference Path")),
            _ => return Err(fail("the input has another type there")),
        };
    }
    *node = result;
    Ok(output)
}

/// Fill in a Payload Template.  `dollar` is what `$` stands for.
pub fn payload(template: &Value, dollar: &Value, scope: &Scope<'_>) -> Result<Value, StateError> {
    match template {
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| {
                let Some(plain) = name.strip_suffix(".$") else {
                    return Ok((name.clone(), payload(value, dollar, scope)?));
                };
                let expression = value.as_str().ok_or_else(|| {
                    StateError::runtime(format!(
                        "The value for the field '{name}' must be a STRING that contains a \
                         JSONPath or an intrinsic function"
                    ))
                })?;
                Ok((
                    plain.to_string(),
                    path_or_intrinsic(expression, dollar, scope)?,
                ))
            })
            .collect::<Result<Map<_, _>, StateError>>()
            .map(Value::Object),
        Value::Array(items) => items
            .iter()
            .map(|item| payload(item, dollar, scope))
            .collect(),
        other => Ok(other.clone()),
    }
}

/// Evaluate a path or an intrinsic function call.
pub fn path_or_intrinsic(
    expression: &str,
    dollar: &Value,
    scope: &Scope<'_>,
) -> Result<Value, StateError> {
    if expression.starts_with('$') {
        query(expression, dollar, scope).map_err(|e| StateError::new(PARAMETER_PATH_FAILURE, e))
    } else {
        intrinsics::evaluate(expression, dollar, scope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(path: &str, input: &Value) -> Result<Value, String> {
        let variables = json!({"order": {"total": 7}});
        query(
            path,
            input,
            &Scope {
                input,
                context: &json!({"DayOfWeek": "TUESDAY"}),
                variables: variables.as_object().unwrap(),
            },
        )
    }

    #[test]
    fn names_may_hold_what_rfc_9535_forbids() {
        let input = json!({"delivery-partner": "UQS", "foo@bar": {"b.z": 1}, "Ж中": 2});
        assert_eq!(at("$.delivery-partner", &input).unwrap(), "UQS");
        assert_eq!(at(r"$.foo\@bar.b\.z", &input).unwrap(), 1);
        assert_eq!(at("$['foo@bar'][\"b.z\"]", &input).unwrap(), 1);
        assert_eq!(at("$.Ж中", &input).unwrap(), 2);
    }

    #[test]
    fn roots() {
        let input = json!({"a": [1, 2, 3]});
        assert_eq!(at("$", &input).unwrap(), input);
        assert_eq!(at("$.a[0]", &input).unwrap(), 1);
        assert_eq!(at("$.a[-1]", &input).unwrap(), 3);
        assert_eq!(at("$$.DayOfWeek", &input).unwrap(), "TUESDAY");
        assert_eq!(at("$order.total", &input).unwrap(), 7);
        for missing in [
            "$.b", "$.a[3]", "$.a[-4]", "$.a.b", "$nothing", "a", "$.", "$.a[",
        ] {
            assert!(at(missing, &input).is_err(), "{missing}");
        }
    }

    #[test]
    fn paths_that_can_select_several_nodes_give_arrays() {
        let input = json!({
            "vals": [0, 10, 20, 30],
            "my-books": [{"p": 5, "t": "a"}, {"p": 15, "t": "b"}],
        });
        assert_eq!(at("$.vals[-3:]", &input).unwrap(), json!([10, 20, 30]));
        assert_eq!(at("$.vals[0,1]", &input).unwrap(), json!([0, 10]));
        assert_eq!(at("$.my-books[*].t", &input).unwrap(), json!(["a", "b"]));
        assert_eq!(at("$.my-books.*.t", &input).unwrap(), json!(["a", "b"]));
        assert_eq!(at("$..t", &input).unwrap(), json!(["a", "b"]));
        assert_eq!(
            at("$.my-books[?(@.p < 10)].t", &input).unwrap(),
            json!(["a"])
        );
        assert_eq!(at("$.vals[?(@ > 99)]", &input).unwrap(), json!([]));
    }

    #[test]
    fn names_in_filters_may_have_any_character() {
        let input = json!({"min-total": 5, "orders": [
            {"order-type": "x.y-z", "n-n": {"a-b": 1}, "t": 9},
            {"order-type": "q", "t": 1},
        ]});
        let none = json!({});
        let scope = Scope {
            input: &input,
            context: &none,
            variables: none.as_object().unwrap(),
        };
        for filter in [
            "@.order-type == 'x.y-z'",
            "@.order-type=='x.y-z'",
            "@['order-type'] == \"x.y-z\"",
            "@.n-n.a-b == 1",
            "@['n-n'].a-b == 1",
            "@.n-n",
            "(@.t > 1.5 && @.order-type != '@.t')",
            "@.t > $.min-total",
        ] {
            assert_eq!(
                query(&format!("$.orders[?({filter})].t"), &input, &scope).unwrap(),
                json!([9]),
                "{filter}"
            );
        }
        assert_eq!(
            query("$.orders[?(@.t == 1)].order-type", &input, &scope).unwrap(),
            json!(["q"])
        );
    }

    #[test]
    fn results_are_inserted_as_the_specification_shows() {
        let input = json!({"master": {"detail": [1, 2, 3]}});
        let insert = |path| insert(path, &input, json!(6));
        assert_eq!(insert("$").unwrap(), 6);
        assert_eq!(
            insert("$.master.detail").unwrap(),
            json!({"master": {"detail": 6}})
        );
        assert_eq!(
            insert("$.master.result.sum").unwrap(),
            json!({"master": {"detail": [1, 2, 3], "result": {"sum": 6}}})
        );
        assert_eq!(
            insert("$.master.detail[1]").unwrap(),
            json!({"master": {"detail": [1, 6, 3]}})
        );
        for path in [
            "$.master.detail.x",
            "$.master.detail[9]",
            "$.master[*]",
            "$$.x",
        ] {
            assert_eq!(insert(path).unwrap_err().name(), RESULT_PATH_MATCH_FAILURE);
        }
        assert_eq!(
            super::insert("$.x", &json!("foo"), json!(1))
                .unwrap_err()
                .name(),
            RESULT_PATH_MATCH_FAILURE
        );
    }

    /// The Payload Template example of the States Language specification.
    #[test]
    fn payload_templates() {
        let input = json!({"flagged": 7, "vals": [0, 10, 20, 30, 40, 50]});
        let context = json!({"DayOfWeek": "TUESDAY"});
        let variables = Map::new();
        let scope = Scope {
            input: &input,
            context: &context,
            variables: &variables,
        };
        let template = json!({
            "flagged": true,
            "parts": {"first.$": "$.vals[0]", "last3.$": "$.vals[-3:]"},
            "weekday.$": "$$.DayOfWeek",
            "formattedOutput.$": "States.Format('Today is {}', $$.DayOfWeek)",
        });
        assert_eq!(
            payload(&template, &input, &scope).unwrap(),
            json!({
                "flagged": true,
                "parts": {"first": 0, "last3": [30, 40, 50]},
                "weekday": "TUESDAY",
                "formattedOutput": "Today is TUESDAY",
            })
        );
        let missing = payload(&json!({"a.$": "$.nope"}), &input, &scope).unwrap_err();
        assert_eq!(missing.name(), PARAMETER_PATH_FAILURE);
    }
}
