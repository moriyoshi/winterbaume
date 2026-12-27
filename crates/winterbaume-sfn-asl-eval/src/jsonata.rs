//! JSONata strings ( `{% ... %}` ), evaluated with `jsonata-rs`.

use std::time::Duration;

use jsonata_rs::{Binding, Context, Expression, FunctionContext, ValueRef};
use serde_json::{Map, Value, json};

use crate::functions;
use crate::jsonpath::Scope;
use crate::runtime_error::StateError;

/// How long AWS lets one expression run.
const TIME_LIMIT: Duration = Duration::from_secs(1);
/// Deep enough for real expressions; together with [`STACK_SIZE`], keeps
/// runaway recursion from overflowing the stack.
const MAX_DEPTH: usize = 500;
/// One level of recursion through `$map` and the like takes many frames, so
/// the 2 MiB of an ordinary thread are not enough for [`MAX_DEPTH`].  Memory
/// is only used as far as the stack grows.
///
/// The library does not count recursion through `$sort`, nor through `$map`
/// and the like in tail position ( `function($n) { $map([1], $f) }` ), so
/// endless recursion of that kind still overflows any stack.
const STACK_SIZE: usize = 64 << 20;

/// What `$states` holds besides `input` and `context`, in the fields that
/// may refer to it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Outcome<'a> {
    pub result: Option<&'a Value>,
    pub error_output: Option<&'a Value>,
}

/// The expression in a JSONata string, or `None` for any other string.
pub fn expression(text: &str) -> Option<&str> {
    text.strip_prefix("{%")?.strip_suffix("%}")
}

/// Evaluate every JSONata string in `template`, however deeply nested.
pub fn evaluate(
    template: &Value,
    scope: &Scope<'_>,
    outcome: Outcome<'_>,
) -> Result<Value, StateError> {
    if !has_expression(template) {
        return Ok(template.clone());
    }
    std::thread::scope(|threads| {
        std::thread::Builder::new()
            .name("jsonata".into())
            .stack_size(STACK_SIZE)
            .spawn_scoped(threads, || {
                let mut context = context(scope, outcome)?;
                let own_random = scope.variables.contains_key("random");
                walk(template, &mut |text| run(text, &mut context, own_random))
            })
            .map_err(|e| StateError::query(format!("cannot start a thread: {e}")))?
            .join()
            .unwrap_or_else(|_| Err(StateError::query("the evaluation panicked")))
    })
}

fn has_expression(template: &Value) -> bool {
    match template {
        Value::String(text) => expression(text).is_some(),
        Value::Array(items) => items.iter().any(has_expression),
        Value::Object(fields) => fields.values().any(has_expression),
        _ => false,
    }
}

fn walk(
    template: &Value,
    evaluate: &mut dyn FnMut(&str) -> Result<Value, StateError>,
) -> Result<Value, StateError> {
    match template {
        Value::String(text) => match expression(text) {
            Some(expression) => evaluate(expression),
            None => Ok(template.clone()),
        },
        Value::Array(items) => items.iter().map(|item| walk(item, evaluate)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| Ok((name.clone(), walk(value, evaluate)?)))
            .collect::<Result<Map<_, _>, StateError>>()
            .map(Value::Object),
        other => Ok(other.clone()),
    }
}

fn context(scope: &Scope<'_>, outcome: Outcome<'_>) -> Result<Context, StateError> {
    let mut context = Context::new();
    context
        .set_time_limit(Some(TIME_LIMIT))
        .set_max_depth(Some(MAX_DEPTH));
    let mut states = json!({"input": scope.input, "context": scope.context});
    if let Some(result) = outcome.result {
        states["result"] = result.clone();
    }
    if let Some(error_output) = outcome.error_output {
        states["errorOutput"] = error_output.clone();
    }

    // `$eval` does not exist in Step Functions.
    context.bind("eval", Binding::undefined());
    register(&mut context, "parse", 1, |arguments| {
        let text = arguments
            .first()
            .and_then(|v| v.as_str())
            .ok_or("the argument must be a string")?;
        serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))
    });
    register(&mut context, "partition", 2, |arguments| {
        let items: Vec<Value> = json_of(arguments.first())
            .and_then(|v| v.as_array().cloned())
            .ok_or("the first argument must be an array")?;
        functions::partition(&items, integer(arguments.get(1))?)
    });
    register(&mut context, "range", 3, |arguments| {
        functions::range(
            integer(arguments.first())?,
            integer(arguments.get(1))?,
            integer(arguments.get(2))?,
        )
        .map(Value::from)
    });
    register(&mut context, "hash", 2, |arguments| {
        let algorithm = arguments
            .get(1)
            .and_then(|v| v.as_str())
            .ok_or("the second argument must name an algorithm")?;
        functions::hash(
            &json_of(arguments.first()).ok_or("the first argument is undefined")?,
            algorithm,
        )
        .map(Value::from)
    });
    register(&mut context, "wbSeededRandom", 1, |arguments| {
        Ok(functions::random(Some(integer(arguments.first())?)).into())
    });
    // After the functions, which a variable of the same name shadows.
    let states = std::iter::once(("states", &states));
    for (name, value) in scope
        .variables
        .iter()
        .map(|(name, value)| (name.as_str(), value))
        .chain(states)
    {
        context
            .bind_json(name, &value.to_string())
            .map_err(|e| StateError::query(e.message()))?;
    }
    Ok(context)
}

fn json_of(value: Option<&ValueRef<'_>>) -> Option<Value> {
    serde_json::from_str(&value?.to_json()?).ok()
}

/// Step Functions rounds the integer arguments of its functions down.
fn integer(value: Option<&ValueRef<'_>>) -> Result<i64, String> {
    value
        .and_then(|v| v.as_f64())
        .map(|n| n.floor() as i64)
        .ok_or_else(|| "an argument must be a number".to_string())
}

fn register(
    context: &mut Context,
    name: &'static str,
    arity: usize,
    function: impl Fn(&[ValueRef<'_>]) -> Result<Value, String> + Send + Sync + 'static,
) {
    context.register_function(name, arity, move |context, arguments| {
        function(arguments)
            .map(|value| allocate(context, &value))
            .map_err(|why| {
                jsonata_rs::Error::D3141Assert(context.char_index(), format!("${name}: {why}"))
            })
    });
}

fn allocate<'a>(context: &FunctionContext<'a, '_>, value: &Value) -> ValueRef<'a> {
    match value {
        Value::Null => context.null(),
        Value::Bool(b) => context.bool(*b),
        Value::Number(n) => context.number(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => context.string(s),
        Value::Array(items) => {
            let items: Vec<_> = items.iter().map(|item| allocate(context, item)).collect();
            context.array(items)
        }
        Value::Object(fields) => {
            let fields: Vec<_> = fields
                .iter()
                .map(|(name, value)| (name.as_str(), allocate(context, value)))
                .collect();
            context.object(fields)
        }
    }
}

fn run(text: &str, context: &mut Context, own_random: bool) -> Result<Value, StateError> {
    let fail = |why: String| {
        StateError::query(format!(
            "The JSONata expression '{}' failed: {why}",
            text.trim()
        ))
    };
    // The library's `$random` takes no seed and cannot be replaced by a
    // registered function, but a variable shadows it.
    let seeded;
    let source = if text.contains("$random") && !own_random {
        seeded = format!(
            "($wbPlainRandom := $random; $random := function($seed) {{ \
             $exists($seed) ? $wbSeededRandom($seed) : $wbPlainRandom() }}; {text})"
        );
        &seeded
    } else {
        text
    };
    let parsed = Expression::parse(source).map_err(|e| fail(e.message()))?;
    let value = context
        .evaluate_empty(&parsed)
        .map_err(|e| fail(e.message()))?;
    let json = value
        .to_json()
        .ok_or_else(|| fail("it returned nothing (undefined)".into()))?;
    serde_json::from_str(&json).map_err(|e| fail(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_error::QUERY_EVALUATION_ERROR;

    fn eval(template: Value, input: Value) -> Result<Value, StateError> {
        let context = json!({"Task": {"Token": "tok"}});
        let variables = json!({"x": 5, "make": "Infiniti"});
        let result = json!({"Payload": {"next": "gate"}});
        let error = json!({"Error": "E", "Cause": "C"});
        evaluate(
            &template,
            &Scope {
                input: &input,
                context: &context,
                variables: variables.as_object().unwrap(),
            },
            Outcome {
                result: Some(&result),
                error_output: Some(&error),
            },
        )
    }

    /// Every kind of expression in the workflow of issue #97.
    #[test]
    fn expressions_of_issue_97() {
        let input = json!({
            "jobId": "j", "next": "run", "review": {"a": 1}, "outbox": [1], "after": "gate",
            "gate": {"timeoutSeconds": 21600},
        });
        for (text, expected) in [
            ("{% $states.input %}", input.clone()),
            (
                "{% {'jobId': $states.input.jobId} %}",
                json!({"jobId": "j"}),
            ),
            ("{% $states.input.next = 'run' %}", json!(true)),
            ("{% $states.input.gate.timeoutSeconds %}", json!(21600)),
            ("{% $states.result.Payload %}", json!({"next": "gate"})),
            ("{% $states.context.Task.Token %}", json!("tok")),
            (
                "{% $states.errorOutput %}",
                json!({"Error": "E", "Cause": "C"}),
            ),
            (
                "{% $exists($states.input.Error) ? $string($states.input.Error) : 'unknown' %}",
                json!("unknown"),
            ),
            (
                "{% $merge([{'a': 1}, {'next': 'finalize', 'failure': {'error': \
                 $states.errorOutput.Error, 'cause': $states.errorOutput.Cause}}]) %}",
                json!({"a": 1, "next": "finalize", "failure": {"error": "E", "cause": "C"}}),
            ),
            (
                "{% $merge([$sift($states.input, function($v, $k) { $k != 'outbox' and \
                 $k != 'after' and $k != 'review' and $k != 'gate' }), {'next': \
                 $exists($states.input.after) ? $states.input.after : 'done'}]) %}",
                json!({"jobId": "j", "next": "gate"}),
            ),
        ] {
            assert_eq!(
                eval(json!(text), input.clone()).unwrap(),
                expected,
                "{text}"
            );
        }
    }

    #[test]
    fn nested_strings_keep_their_json_types() {
        assert_eq!(
            eval(
                json!({"step": "gate", "state": "{% $states.input %}", "l": [1, "{% $x + 1 %}"],
                    "plain": "{% no", "spaced": " {% 1 %}"}),
                json!({"n": [1, 2.5, null]}),
            )
            .unwrap(),
            json!({"step": "gate", "state": {"n": [1, 2.5, null]}, "l": [1, 6],
                "plain": "{% no", "spaced": " {% 1 %}"})
        );
    }

    #[test]
    fn functions_step_functions_adds() {
        for (text, expected) in [
            (
                "{% $partition([1,2,3,4,5], 2) %}",
                json!([[1, 2], [3, 4], [5]]),
            ),
            ("{% $range(1, 9, 4) %}", json!([1, 5, 9])),
            (
                "{% $hash('abc', 'SHA-1') %}",
                json!("a9993e364706816aba3e25717850c26c9cd0d89d"),
            ),
            (
                "{% $parse('{\"a\": [1, null]}') %}",
                json!({"a": [1, null]}),
            ),
            ("{% $random(3) = $random(3) %}", json!(true)),
            ("{% $random() < 1 %}", json!(true)),
            ("{% $length($uuid()) %}", json!(36)),
            ("{% $year := 3 %}", json!(3)),
        ] {
            assert_eq!(eval(json!(text), json!({})).unwrap(), expected, "{text}");
        }
    }

    #[test]
    fn variables_may_have_the_names_of_functions() {
        let nothing = json!({});
        let variables = json!({"plain": "abc", "range": 7, "hash": "h", "wide": 1});
        let eval = |text: &str, variables: &Value| {
            evaluate(
                &json!(text),
                &Scope {
                    input: &nothing,
                    context: &nothing,
                    variables: variables.as_object().unwrap(),
                },
                Outcome::default(),
            )
        };
        for (text, expected) in [
            ("{% $random() < 1 ? $plain %}", json!("abc")),
            ("{% [$range, $hash] %}", json!([7, "h"])),
        ] {
            assert_eq!(eval(text, &variables).unwrap(), expected, "{text}");
        }
        assert_eq!(eval("{% $random %}", &json!({"random": 4})).unwrap(), 4);
    }

    #[test]
    fn failures_are_query_evaluation_errors() {
        for text in [
            "{% $states.input.gone %}",
            "{% 1 + 'a' %}",
            "{% ( %}",
            "{% $eval('1') %}",
            "{% $range(1, 9, 0) %}",
            "{% $partition(3, 1) %}",
            "{% ($f := function($n) { $f($n + 1) + 1 }; $f(0)) %}",
            "{% ($f := function($n) { $f($n + 1) }; $f(0)) %}",
            "{% ($f := function($n) { $map([1], function($v) { $f($n + 1) + 1 }) }; $f(0)) %}",
            "{% ($f := function($n) { $reduce([1, 2], function($a, $b) { $f($n) + 1 }) }; $f(0)) %}",
            "{% ($f := function($n) { {'a': [{'b': [$f($n + 1)]}]} }; $f(0)) %}",
            "{% ($f := function($n) { $n < 0 ? 1 : ($x := [($f($n + 1))[0]]; $x) }; $f(0)) %}",
        ] {
            let error = eval(json!(text), json!({})).unwrap_err();
            assert_eq!(error.name(), QUERY_EVALUATION_ERROR, "{text}");
        }
    }
}
