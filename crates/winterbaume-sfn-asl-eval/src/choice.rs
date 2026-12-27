//! Choice rules of JSONPath states.

use chrono::{DateTime, FixedOffset};
use serde_json::Value;

use crate::jsonpath::{Scope, is_present, query};
use crate::runtime_error::StateError;

/// Whether `rule` holds.  `dollar` is the effective input.
pub fn holds(rule: &Value, dollar: &Value, scope: &Scope<'_>) -> Result<bool, StateError> {
    if let Some(rules) = rule.get("And").and_then(Value::as_array) {
        for rule in rules {
            if !holds(rule, dollar, scope)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    if let Some(rules) = rule.get("Or").and_then(Value::as_array) {
        for rule in rules {
            if holds(rule, dollar, scope)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if let Some(rule) = rule.get("Not") {
        return Ok(!holds(rule, dollar, scope)?);
    }

    let fields = rule
        .as_object()
        .ok_or_else(|| StateError::runtime("a Choice rule is not an object"))?;
    let (operator, operand) = fields
        .iter()
        .find(|(name, _)| {
            !matches!(
                name.as_str(),
                "Variable" | "Next" | "Comment" | "Assign" | "Output"
            )
        })
        .ok_or_else(|| StateError::runtime("a Choice rule has no comparison operator"))?;
    let path = fields
        .get("Variable")
        .and_then(Value::as_str)
        .ok_or_else(|| StateError::runtime("a Choice rule has no Variable"))?;
    if operator == "IsPresent" {
        let present = is_present(path, dollar, scope).map_err(StateError::runtime)?;
        return Ok(present == expected(operand)?);
    }
    let value = query(path, dollar, scope).map_err(|e| {
        StateError::runtime(format!(
            "Invalid path '{path}': The choice state's condition path references an invalid \
             value. {e}"
        ))
    })?;
    let is = |kind: bool| Ok(kind == expected(operand)?);
    match operator.as_str() {
        "IsNull" => return is(value.is_null()),
        "IsNumeric" => return is(value.is_number()),
        "IsString" => return is(value.is_string()),
        "IsBoolean" => return is(value.is_boolean()),
        "IsTimestamp" => return is(timestamp(&value).is_some()),
        "StringMatches" => {
            let pattern = operand
                .as_str()
                .ok_or_else(|| StateError::runtime("StringMatches takes a string"))?;
            let pattern = parse_pattern(pattern)?;
            return Ok(value.as_str().is_some_and(|v| matches(&pattern, v)));
        }
        _ => {}
    }

    let referenced;
    let (operator, operand) = match operator.strip_suffix("Path") {
        Some(operator) => {
            let path = operand
                .as_str()
                .ok_or_else(|| StateError::runtime(format!("{operator}Path takes a path")))?;
            referenced = query(path, dollar, scope).map_err(StateError::runtime)?;
            (operator, &referenced)
        }
        None => (operator.as_str(), operand),
    };
    compare(operator, &value, operand)
        .ok_or_else(|| StateError::runtime(format!("unknown Choice operator '{operator}'")))
}

fn expected(operand: &Value) -> Result<bool, StateError> {
    operand
        .as_bool()
        .ok_or_else(|| StateError::runtime("a type test of a Choice rule takes a boolean"))
}

/// `None` for an unknown operator; values of the wrong type compare false.
fn compare(operator: &str, value: &Value, operand: &Value) -> Option<bool> {
    use std::cmp::Ordering::{self, Equal, Greater, Less};
    let (ordering, relation): (Option<Ordering>, &str) =
        if let Some(relation) = operator.strip_prefix("String") {
            let ordering = value.as_str().zip(operand.as_str());
            (ordering.map(|(a, b)| a.cmp(b)), relation)
        } else if let Some(relation) = operator.strip_prefix("Numeric") {
            let ordering = value.as_f64().zip(operand.as_f64());
            (ordering.and_then(|(a, b)| a.partial_cmp(&b)), relation)
        } else if let Some(relation) = operator.strip_prefix("Timestamp") {
            let ordering = timestamp(value).zip(timestamp(operand));
            (ordering.map(|(a, b)| a.cmp(&b)), relation)
        } else if operator == "BooleanEquals" {
            let ordering = value.as_bool().zip(operand.as_bool());
            (ordering.map(|(a, b)| a.cmp(&b)), "Equals")
        } else {
            return None;
        };
    let accepted: &[Ordering] = match relation {
        "Equals" => &[Equal],
        "LessThan" => &[Less],
        "GreaterThan" => &[Greater],
        "LessThanEquals" => &[Less, Equal],
        "GreaterThanEquals" => &[Greater, Equal],
        _ => return None,
    };
    Some(ordering.is_some_and(|o| accepted.contains(&o)))
}

/// An RFC 3339 timestamp with the uppercase `T` and `Z` that ASL asks for.
pub fn parse_timestamp(text: &str) -> Option<DateTime<FixedOffset>> {
    (text.contains('T') && !text.contains('z'))
        .then(|| DateTime::parse_from_rfc3339(text).ok())
        .flatten()
}

fn timestamp(value: &Value) -> Option<DateTime<FixedOffset>> {
    value.as_str().and_then(parse_timestamp)
}

/// The characters of a `StringMatches` pattern; `None` is a wildcard.
fn parse_pattern(pattern: &str) -> Result<Vec<Option<char>>, StateError> {
    let mut out = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '*' => None,
            '\\' => Some(
                chars
                    .next()
                    .filter(|c| matches!(c, '*' | '\\'))
                    .ok_or_else(|| {
                        StateError::runtime("a backslash in StringMatches escapes nothing")
                    })?,
            ),
            c => Some(c),
        });
    }
    Ok(out)
}

fn matches(pattern: &[Option<char>], text: &str) -> bool {
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    // Where to go back to: the last wildcard, and how much it has taken.
    let mut wildcard: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some(None) => {
                wildcard = Some((p, t));
                p += 1;
            }
            Some(Some(c)) if *c == text[t] => {
                p += 1;
                t += 1;
            }
            _ => {
                let Some((at, taken)) = wildcard else {
                    return false;
                };
                wildcard = Some((at, taken + 1));
                p = at + 1;
                t = taken + 1;
            }
        }
    }
    pattern[p..].iter().all(Option::is_none)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, json};

    fn check(rule: Value, input: Value) -> Result<bool, StateError> {
        let (context, variables) = (json!({}), Map::new());
        let scope = Scope {
            input: &input,
            context: &context,
            variables: &variables,
        };
        holds(&rule, &input, &scope)
    }

    #[test]
    fn comparisons() {
        let input = json!({
            "s": "b", "n": 20, "f": 20.0, "b": true, "z": null, "limit": 10,
            "t": "2016-03-14T01:59:00Z", "u": "2016-03-14T02:59:00+01:00",
        });
        for (rule, expected) in [
            (json!({"Variable": "$.s", "StringEquals": "b"}), true),
            (json!({"Variable": "$.s", "StringLessThan": "b"}), false),
            (
                json!({"Variable": "$.s", "StringLessThanEquals": "b"}),
                true,
            ),
            (json!({"Variable": "$.n", "NumericEquals": 20.0}), true),
            (json!({"Variable": "$.f", "NumericEquals": 20}), true),
            (json!({"Variable": "$.n", "StringEquals": "20"}), false),
            (
                json!({"Variable": "$.n", "NumericGreaterThanPath": "$.limit"}),
                true,
            ),
            (json!({"Variable": "$.b", "BooleanEquals": true}), true),
            (
                json!({"Variable": "$.t", "TimestampEqualsPath": "$.u"}),
                true,
            ),
            (json!({"Variable": "$.t", "IsTimestamp": true}), true),
            (json!({"Variable": "$.s", "IsTimestamp": false}), true),
            (json!({"Variable": "$.z", "IsNull": true}), true),
            (json!({"Variable": "$.n", "IsNumeric": true}), true),
            (json!({"Variable": "$.gone", "IsPresent": false}), true),
            (json!({"Variable": "$.gone", "IsPresent": true}), false),
            (
                json!({"Not": {"Variable": "$.s", "StringEquals": "b"}}),
                false,
            ),
            // The second operand would be an error, but is not reached.
            (
                json!({"And": [{"Variable": "$.gone", "IsPresent": true},
                    {"Variable": "$.gone", "NumericEquals": 1}]}),
                false,
            ),
            (
                json!({"Or": [{"Variable": "$.n", "NumericLessThan": 1},
                    {"Variable": "$.n", "NumericGreaterThanEquals": 20}]}),
                true,
            ),
        ] {
            assert_eq!(
                check(rule.clone(), input.clone()).unwrap(),
                expected,
                "{rule}"
            );
        }
    }

    #[test]
    fn a_missing_variable_is_an_error() {
        let rule = json!({"Variable": "$.gone", "StringEquals": "x"});
        assert_eq!(check(rule, json!({})).unwrap_err().name(), "States.Runtime");
        // So is a path that is none, even when only its presence matters.
        let rule = json!({"Variable": "$.a[?(@.b ==== 1)]", "IsPresent": false});
        let input = json!({"a": [{"b": 1}]});
        assert_eq!(check(rule, input).unwrap_err().name(), "States.Runtime");
    }

    #[test]
    fn string_patterns() {
        for (pattern, text, expected) in [
            ("foo*.log", "foo23.log", true),
            ("*.log", "zebra.log", true),
            ("foo*.*", "foobar.zebra", true),
            ("*a*b", "xaxbxb", true),
            ("*a*b", "xaxbx", false),
            (r"a\*b", "a*b", true),
            (r"a\*b", "axb", false),
            ("", "", true),
            ("", "a", false),
        ] {
            let rule = json!({"Variable": "$", "StringMatches": pattern});
            assert_eq!(
                check(rule, json!(text)).unwrap(),
                expected,
                "{pattern} {text}"
            );
        }
        let open = json!({"Variable": "$", "StringMatches": "a\\"});
        assert!(check(open, json!("a")).is_err());
    }
}
