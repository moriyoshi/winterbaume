//! What goes into a state and what comes out of it, in either query
//! language.  Running the work in between is the caller's part.

use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::choice;
use crate::definition::{Catcher, QueryLanguage, StateDef};
use crate::jsonata::{self, Outcome};
use crate::jsonpath::{self, Scope};
use crate::runtime_error::{DATA_LIMIT_EXCEEDED, NO_CHOICE_MATCHED, StateError};

/// The most UTF-8 bytes of JSON a state may take or give.
pub const MAX_DATA_BYTES: usize = 262_144;

type Fields = Map<String, Value>;

/// A state's output, and the variables it assigns.
#[derive(Debug, Clone, PartialEq)]
pub struct Completion {
    pub output: Value,
    pub assigned: Fields,
}

/// The transition a `Choice` state takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    pub next: String,
    pub completion: Completion,
}

/// `States.DataLimitExceeded` when `value` is too large to pass on.
pub fn check_size(value: &Value, what: &str) -> Result<(), StateError> {
    if value.to_string().len() > MAX_DATA_BYTES {
        return Err(StateError::new(
            DATA_LIMIT_EXCEEDED,
            format!(
                "The {what} exceeded the maximum number of bytes service limit ({MAX_DATA_BYTES})."
            ),
        ));
    }
    Ok(())
}

/// Apply `InputPath` or `OutputPath`: absent keeps the value, null empties it.
fn filter(
    fields: &Fields,
    name: &str,
    value: &Value,
    scope: &Scope<'_>,
) -> Result<Value, StateError> {
    match fields.get(name) {
        None => Ok(value.clone()),
        Some(Value::Null) => Ok(json!({})),
        Some(Value::String(path)) => {
            jsonpath::query(path, value, scope).map_err(StateError::runtime)
        }
        Some(_) => Err(StateError::runtime(format!("{name} must be a path"))),
    }
}

/// The JSON object that an `Assign` field yields.
fn assign(
    fields: &Fields,
    evaluate: impl FnOnce(&Value) -> Result<Value, StateError>,
) -> Result<Fields, StateError> {
    match fields.get("Assign") {
        None => Ok(Fields::new()),
        Some(template) => match evaluate(template)? {
            Value::Object(assigned) if !assigned.contains_key("states") => Ok(assigned),
            Value::Object(_) => Err(StateError::runtime("'states' is a reserved variable")),
            _ => Err(StateError::runtime("Assign must be an object")),
        },
    }
}

/// `Output` ( or `default` ) and `Assign` of a JSONata state, catcher or rule.
fn complete_jsonata(
    fields: &Fields,
    default: &Value,
    scope: &Scope<'_>,
    outcome: Outcome<'_>,
) -> Result<Completion, StateError> {
    Ok(Completion {
        assigned: assign(fields, |t| jsonata::evaluate(t, scope, outcome))?,
        output: match fields.get("Output") {
            Some(template) => jsonata::evaluate(template, scope, outcome)?,
            None => default.clone(),
        },
    })
}

/// `ResultPath`: absent replaces the input, null keeps it.
fn place_result(fields: &Fields, input: &Value, result: Value) -> Result<Value, StateError> {
    match fields.get("ResultPath") {
        None => Ok(result),
        Some(Value::Null) => Ok(input.clone()),
        Some(Value::String(path)) => jsonpath::insert(path, input, result),
        Some(_) => Err(StateError::runtime("ResultPath must be a path")),
    }
}

/// What a `Task` hands to its resource, a `Parallel` to its branches, and a
/// `Map` to `ItemsPath`.
pub fn arguments(state: &StateDef, scope: &Scope<'_>) -> Result<Value, StateError> {
    if state.query_language == QueryLanguage::Jsonata {
        return match state.field("Arguments") {
            Some(template) => jsonata::evaluate(template, scope, Outcome::default()),
            None => Ok(scope.input.clone()),
        };
    }
    let input = filter(&state.fields, "InputPath", scope.input, scope)?;
    match state.field("Parameters") {
        // In a Map, Parameters is the old name of ItemSelector.
        Some(template) if state.kind != crate::model::StateType::Map => {
            jsonpath::payload(template, &input, scope)
        }
        _ => Ok(input),
    }
}

/// Finish a `Task`, `Parallel` or `Map` that succeeded with `result`.
pub fn complete(
    state: &StateDef,
    scope: &Scope<'_>,
    result: Value,
) -> Result<Completion, StateError> {
    if state.query_language == QueryLanguage::Jsonata {
        let outcome = Outcome {
            result: Some(&result),
            error_output: None,
        };
        return complete_jsonata(&state.fields, &result, scope, outcome);
    }
    let assigned = assign(&state.fields, |t| jsonpath::payload(t, &result, scope))?;
    let selected = match state.field("ResultSelector") {
        Some(template) => jsonpath::payload(template, &result, scope)?,
        None => result,
    };
    let placed = place_result(&state.fields, scope.input, selected)?;
    Ok(Completion {
        output: filter(&state.fields, "OutputPath", &placed, scope)?,
        assigned,
    })
}

/// Finish a `Pass`, `Wait` or `Succeed`.
pub fn complete_simple(state: &StateDef, scope: &Scope<'_>) -> Result<Completion, StateError> {
    if state.query_language == QueryLanguage::Jsonata {
        return complete_jsonata(&state.fields, scope.input, scope, Outcome::default());
    }
    let input = arguments(state, scope)?;
    let (result, placed) = if state.kind == crate::model::StateType::Pass {
        let result = state.field("Result").cloned().unwrap_or(input);
        let placed = place_result(&state.fields, scope.input, result.clone())?;
        (result, placed)
    } else {
        (input.clone(), input)
    };
    Ok(Completion {
        assigned: assign(&state.fields, |t| jsonpath::payload(t, &result, scope))?,
        output: filter(&state.fields, "OutputPath", &placed, scope)?,
    })
}

/// Finish a state whose error `catcher` takes.
pub fn complete_catch(
    state: &StateDef,
    catcher: &Catcher,
    scope: &Scope<'_>,
    error: &StateError,
) -> Result<Completion, StateError> {
    let error_output = error.output();
    if state.query_language == QueryLanguage::Jsonata {
        let outcome = Outcome {
            result: None,
            error_output: Some(&error_output),
        };
        return complete_jsonata(&catcher.fields, &error_output, scope, outcome);
    }
    Ok(Completion {
        assigned: assign(&catcher.fields, |t| {
            jsonpath::payload(t, &error_output, scope)
        })?,
        output: place_result(&catcher.fields, scope.input, error_output)?,
    })
}

/// Take a `Choice`.
pub fn choose(state: &StateDef, scope: &Scope<'_>) -> Result<Transition, StateError> {
    let jsonata_state = state.query_language == QueryLanguage::Jsonata;
    let input = if jsonata_state {
        scope.input.clone()
    } else {
        filter(&state.fields, "InputPath", scope.input, scope)?
    };
    let rules = state.field("Choices").and_then(Value::as_array);
    let mut chosen = None;
    for rule in rules.into_iter().flatten() {
        let holds = if jsonata_state {
            let condition = rule
                .get("Condition")
                .ok_or_else(|| StateError::runtime("a Choice rule has no Condition"))?;
            jsonata::evaluate(condition, scope, Outcome::default())?
                .as_bool()
                .ok_or_else(|| {
                    StateError::query(format!("The Condition {condition} is not a boolean"))
                })?
        } else {
            choice::holds(rule, &input, scope)?
        };
        if holds {
            chosen = rule.as_object();
            break;
        }
    }
    let (next, fields) = match chosen {
        Some(rule) => (rule.get("Next"), rule),
        None => (state.field("Default"), &state.fields),
    };
    let next = next.and_then(Value::as_str).ok_or_else(|| {
        StateError::new(
            NO_CHOICE_MATCHED,
            format!(
                "No choice rule of the state '{}' matched, and it has no Default",
                state.name
            ),
        )
    })?;
    let completion = if jsonata_state {
        complete_jsonata(fields, scope.input, scope, Outcome::default())?
    } else {
        Completion {
            assigned: assign(fields, |t| jsonpath::payload(t, &input, scope))?,
            output: filter(&state.fields, "OutputPath", &input, scope)?,
        }
    };
    Ok(Transition {
        next: next.to_string(),
        completion,
    })
}

/// The value of a field that may be given indirectly: by a JSONata string,
/// or by a path in the field's `...Path` twin.
fn indirect(state: &StateDef, scope: &Scope<'_>, name: &str) -> Result<Option<Value>, StateError> {
    if let Some(value) = state.field(name) {
        return match state.query_language {
            QueryLanguage::Jsonata => jsonata::evaluate(value, scope, Outcome::default()).map(Some),
            QueryLanguage::JsonPath => Ok(Some(value.clone())),
        };
    }
    let Some(path) = state.field(&format!("{name}Path")).and_then(Value::as_str) else {
        return Ok(None);
    };
    let input = filter(&state.fields, "InputPath", scope.input, scope)?;
    if path.starts_with('$') {
        jsonpath::query(path, &input, scope)
            .map(Some)
            .map_err(StateError::runtime)
    } else {
        jsonpath::path_or_intrinsic(path, &input, scope).map(Some)
    }
}

fn mistyped(state: &StateDef, name: &str, wanted: &str, value: &Value) -> StateError {
    let cause = format!(
        "The {name} of the state '{}' must be {wanted}, not {value}",
        state.name
    );
    match state.query_language {
        QueryLanguage::Jsonata => StateError::query(cause),
        QueryLanguage::JsonPath => StateError::runtime(cause),
    }
}

fn whole_number(
    state: &StateDef,
    scope: &Scope<'_>,
    name: &str,
    minimum: f64,
) -> Result<Option<u64>, StateError> {
    let Some(value) = indirect(state, scope, name)? else {
        return Ok(None);
    };
    value
        .as_f64()
        .filter(|n| *n >= minimum && *n <= 99_999_999.0 && n.fract() == 0.0)
        .map(|n| Some(n as u64))
        .ok_or_else(|| {
            let wanted = format!("an integer from {minimum} to 99999999");
            mistyped(state, name, &wanted, &value)
        })
}

/// `TimeoutSeconds` or `HeartbeatSeconds`.
pub fn timeout(
    state: &StateDef,
    scope: &Scope<'_>,
    name: &str,
) -> Result<Option<Duration>, StateError> {
    Ok(whole_number(state, scope, name, 1.0)?.map(Duration::from_secs))
}

/// How long a `Wait` lasts, from `now`.
pub fn wait(
    state: &StateDef,
    scope: &Scope<'_>,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Duration, StateError> {
    if let Some(seconds) = whole_number(state, scope, "Seconds", 0.0)? {
        return Ok(Duration::from_secs(seconds));
    }
    let value = indirect(state, scope, "Timestamp")?.ok_or_else(|| {
        StateError::runtime(format!("The Wait state '{}' says no time", state.name))
    })?;
    let until = value
        .as_str()
        .and_then(choice::parse_timestamp)
        .ok_or_else(|| mistyped(state, "Timestamp", "a timestamp", &value))?;
    // A time in the past does not wait.
    Ok((until.to_utc() - now).to_std().unwrap_or_default())
}

/// The error of a `Fail` state.
pub fn fail(state: &StateDef, scope: &Scope<'_>) -> Result<StateError, StateError> {
    let text = |name| match indirect(state, scope, name)? {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(mistyped(state, name, "a string", &other)),
    };
    Ok(StateError {
        error: text("Error")?,
        cause: text("Cause")?,
    })
}

/// The items of a `Map`, and how many of them may run at once ( 0: all ).
pub fn map_items(state: &StateDef, scope: &Scope<'_>) -> Result<(Vec<Value>, usize), StateError> {
    let value = match state.query_language {
        QueryLanguage::Jsonata => match state.field("Items") {
            Some(items) => jsonata::evaluate(items, scope, Outcome::default())?,
            None => scope.input.clone(),
        },
        QueryLanguage::JsonPath => {
            let input = arguments(state, scope)?;
            filter(&state.fields, "ItemsPath", &input, scope)?
        }
    };
    let Value::Array(items) = value else {
        return Err(mistyped(state, "items", "an array", &value));
    };
    let concurrency = whole_number(state, scope, "MaxConcurrency", 0.0)?.unwrap_or(0);
    Ok((items, concurrency as usize))
}

/// The input of one iteration.  `scope.context` holds `Map.Item`.
pub fn map_item_input(
    state: &StateDef,
    scope: &Scope<'_>,
    item: Value,
) -> Result<Value, StateError> {
    let selector = state
        .field("ItemSelector")
        .or_else(|| match state.query_language {
            QueryLanguage::JsonPath => state.field("Parameters"),
            QueryLanguage::Jsonata => None,
        });
    let Some(selector) = selector else {
        return Ok(item);
    };
    match state.query_language {
        QueryLanguage::Jsonata => jsonata::evaluate(selector, scope, Outcome::default()),
        QueryLanguage::JsonPath => {
            let input = arguments(state, scope)?;
            jsonpath::payload(selector, &input, scope)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::parse_definition;

    /// The state `S` made of `fields`, in the given language.
    fn state(language: &str, fields: Value) -> StateDef {
        let mut fields = fields;
        if fields["Type"] != "Choice" && fields["Type"] != "Succeed" && fields["Type"] != "Fail" {
            fields["End"] = json!(true);
        }
        let definition = json!({"QueryLanguage": language, "StartAt": "S",
            "States": {"S": fields, "T": {"Type": "Succeed"}, "U": {"Type": "Succeed"}}});
        parse_definition(&definition.to_string())
            .unwrap()
            .states
            .remove("S")
            .unwrap()
    }

    fn with_scope<T>(input: Value, run: impl FnOnce(&Scope<'_>) -> T) -> T {
        let context = json!({"Map": {"Item": {"Index": 0, "Value": "v"}}});
        let variables = json!({"x": 5});
        run(&Scope {
            input: &input,
            context: &context,
            variables: variables.as_object().unwrap(),
        })
    }

    #[test]
    fn jsonpath_task_flow() {
        let task = state(
            "JSONPath",
            json!({"Type": "Task", "Resource": "r", "InputPath": "$.numbers",
                "Parameters": {"a.$": "$.val1", "b": 2},
                "ResultSelector": {"total.$": "$.sum"},
                "ResultPath": "$.result", "OutputPath": "$.result",
                "Assign": {"raw.$": "$.sum"}}),
        );
        with_scope(json!({"numbers": {"val1": 3}}), |scope| {
            assert_eq!(arguments(&task, scope).unwrap(), json!({"a": 3, "b": 2}));
            let done = complete(&task, scope, json!({"sum": 7})).unwrap();
            assert_eq!(done.output, json!({"total": 7}));
            assert_eq!(Value::Object(done.assigned), json!({"raw": 7}));
        });
    }

    #[test]
    fn null_paths_discard() {
        let task = |fields: Value| {
            let mut all = json!({"Type": "Task", "Resource": "r"});
            all.as_object_mut()
                .unwrap()
                .extend(fields.as_object().unwrap().clone());
            state("JSONPath", all)
        };
        with_scope(json!({"a": 1}), |scope| {
            let input = arguments(&task(json!({"InputPath": null})), scope).unwrap();
            assert_eq!(input, json!({}));
            let output = |fields| complete(&task(fields), scope, json!(9)).unwrap().output;
            assert_eq!(output(json!({"ResultPath": null})), json!({"a": 1}));
            assert_eq!(output(json!({"OutputPath": null})), json!({}));
            assert_eq!(output(json!({})), json!(9));
        });
    }

    #[test]
    fn jsonata_outputs_default_to_the_result_or_the_input() {
        with_scope(json!({"a": 1}), |scope| {
            let task = state("JSONata", json!({"Type": "Task", "Resource": "r"}));
            assert_eq!(complete(&task, scope, json!(9)).unwrap().output, 9);
            let pass = state("JSONata", json!({"Type": "Pass"}));
            assert_eq!(
                complete_simple(&pass, scope).unwrap().output,
                json!({"a": 1})
            );
        });
    }

    /// `Assign` sees the variables as they were on entry, and so does `Output`.
    #[test]
    fn assignments_take_effect_afterwards() {
        let pass = state(
            "JSONata",
            json!({"Type": "Pass", "Assign": {"x": 42, "old": "{% $x %}"}, "Output": "{% $x %}"}),
        );
        with_scope(json!({}), |scope| {
            let done = complete_simple(&pass, scope).unwrap();
            assert_eq!(Value::Object(done.assigned), json!({"x": 42, "old": 5}));
            assert_eq!(done.output, 5);
        });
    }

    #[test]
    fn pass_results_are_placed() {
        let pass = state(
            "JSONPath",
            json!({"Type": "Pass", "Result": {"x": 1}, "ResultPath": "$.coords"}),
        );
        with_scope(json!({"georefOf": "Home"}), |scope| {
            assert_eq!(
                complete_simple(&pass, scope).unwrap().output,
                json!({"georefOf": "Home", "coords": {"x": 1}})
            );
        });
    }

    #[test]
    fn catchers() {
        let error = StateError::new("E", "why");
        with_scope(json!({"a": 1}), |scope| {
            let output = |language, extra: Value| {
                let mut catcher = json!({"ErrorEquals": ["States.ALL"], "Next": "T"});
                catcher
                    .as_object_mut()
                    .unwrap()
                    .extend(extra.as_object().unwrap().clone());
                let task = state(
                    language,
                    json!({"Type": "Task", "Resource": "r", "Catch": [catcher]}),
                );
                complete_catch(&task, &task.catch[0], scope, &error)
                    .unwrap()
                    .output
            };
            let error_output = json!({"Error": "E", "Cause": "why"});
            assert_eq!(output("JSONPath", json!({})), error_output);
            assert_eq!(output("JSONata", json!({})), error_output);
            assert_eq!(
                output("JSONPath", json!({"ResultPath": "$.info"})),
                json!({"a": 1, "info": error_output})
            );
            assert_eq!(
                output(
                    "JSONata",
                    json!({"Output": "{% $states.errorOutput.Error %}"})
                ),
                "E"
            );
        });
    }

    #[test]
    fn choices() {
        let rule = json!({"Condition": "{% $states.input.go %}", "Next": "T",
            "Assign": {"taken": true}});
        let choice = state(
            "JSONata",
            json!({"Type": "Choice", "Choices": [rule], "Default": "U"}),
        );
        let next = |input| with_scope(input, |scope| choose(&choice, scope));
        let taken = next(json!({"go": true})).unwrap();
        assert_eq!(taken.next, "T");
        assert_eq!(taken.completion.assigned["taken"], true);
        let default = next(json!({"go": false})).unwrap();
        assert_eq!(default.next, "U");
        assert!(default.completion.assigned.is_empty());
        assert_eq!(
            next(json!({"go": "yes"})).unwrap_err().name(),
            "States.QueryEvaluationError"
        );

        let strict = state(
            "JSONPath",
            json!({"Type": "Choice",
                "Choices": [{"Variable": "$.n", "NumericEquals": 1, "Next": "T"}]}),
        );
        let none = with_scope(json!({"n": 2}), |scope| choose(&strict, scope));
        assert_eq!(none.unwrap_err().name(), NO_CHOICE_MATCHED);
    }

    #[test]
    fn times() {
        let now = chrono::DateTime::parse_from_rfc3339("2016-03-14T01:58:00Z")
            .unwrap()
            .to_utc();
        with_scope(
            json!({"s": 7, "t": "2016-03-14T01:59:00Z", "bad": "soon"}),
            |scope| {
                let wait = |language, mut fields: Value| {
                    fields["Type"] = json!("Wait");
                    super::wait(&state(language, fields), scope, now)
                };
                let secs = |d: Result<Duration, StateError>| d.unwrap().as_secs();
                assert_eq!(secs(wait("JSONPath", json!({"Seconds": 3}))), 3);
                assert_eq!(secs(wait("JSONPath", json!({"SecondsPath": "$.s"}))), 7);
                assert_eq!(secs(wait("JSONPath", json!({"TimestampPath": "$.t"}))), 60);
                assert_eq!(
                    secs(wait("JSONata", json!({"Seconds": "{% $states.input.s %}"}))),
                    7
                );
                assert_eq!(
                    secs(wait(
                        "JSONata",
                        json!({"Timestamp": "2001-01-01T00:00:00Z"})
                    )),
                    0
                );
                assert_eq!(
                    wait("JSONata", json!({"Seconds": "{% $states.input.bad %}"}))
                        .unwrap_err()
                        .name(),
                    "States.QueryEvaluationError"
                );
            },
        );
    }

    #[test]
    fn fail_states() {
        with_scope(json!({"Error": "E", "n": 1}), |scope| {
            let fail = |language, mut fields: Value| {
                fields["Type"] = json!("Fail");
                super::fail(&state(language, fields), scope)
            };
            let literal = fail("JSONata", json!({"Error": "Seifert.RunnerStopped"})).unwrap();
            assert_eq!(literal.name(), "Seifert.RunnerStopped");
            assert_eq!(literal.cause, None);
            let paths = fail(
                "JSONPath",
                json!({"ErrorPath": "$.Error", "CausePath": "States.Format('n={}', $.n)"}),
            );
            assert_eq!(paths.unwrap(), StateError::new("E", "n=1"));
            assert!(fail("JSONata", json!({"Cause": "{% $states.input.n %}"})).is_err());
        });
    }

    #[test]
    fn map_inputs() {
        let processor = json!({"StartAt": "A", "States": {"A": {"Type": "Succeed"}}});
        let input = json!({"detail": {"by": "UQS", "shipped": [1, 2]}});
        with_scope(input, |scope| {
            let path = state(
                "JSONPath",
                json!({"Type": "Map", "InputPath": "$.detail", "ItemsPath": "$.shipped",
                    "MaxConcurrency": 2, "ItemProcessor": processor,
                    "ItemSelector": {"parcel.$": "$$.Map.Item.Value", "courier.$": "$.by"}}),
            );
            assert_eq!(
                map_items(&path, scope).unwrap(),
                (vec![json!(1), json!(2)], 2)
            );
            assert_eq!(
                map_item_input(&path, scope, json!(1)).unwrap(),
                json!({"parcel": "v", "courier": "UQS"})
            );
            let not_an_array = state(
                "JSONata",
                json!({"Type": "Map", "Items": "{% $states.input.detail.by %}",
                    "ItemProcessor": processor}),
            );
            assert!(map_items(&not_an_array, scope).is_err());
        });
    }
}
