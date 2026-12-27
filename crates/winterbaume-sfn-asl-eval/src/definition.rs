//! The executable form of a definition.
//!
//! [`crate::model`] holds what the validator needs; this holds what running a
//! state machine needs.  Fields that may carry expressions stay as JSON and
//! are evaluated by [`crate::flow`].

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::model::StateType;
use crate::retry::Retrier;

/// Why a definition cannot be run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct DefinitionError(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryLanguage {
    #[default]
    JsonPath,
    Jsonata,
}

/// A state machine, a `Parallel` branch or a `Map` item processor.
#[derive(Debug, Clone)]
pub struct Machine {
    pub start_at: String,
    pub states: HashMap<String, StateDef>,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct StateDef {
    pub name: String,
    pub kind: StateType,
    pub query_language: QueryLanguage,
    /// The state's own `Next`; `None` for terminal and `Choice` states.
    pub next: Option<String>,
    pub fields: Map<String, Value>,
    pub retry: Vec<Retrier>,
    pub catch: Vec<Catcher>,
    /// `Parallel` branches, or the one item processor of a `Map`.
    pub branches: Vec<Machine>,
    /// A feature this state uses that the interpreter does not run.
    pub unsupported: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Catcher {
    pub error_equals: Vec<String>,
    pub next: String,
    pub fields: Map<String, Value>,
}

impl StateDef {
    pub fn field(&self, name: &str) -> Option<&Value> {
        self.fields.get(name)
    }

    pub fn resource(&self) -> &str {
        self.field("Resource")
            .and_then(Value::as_str)
            .unwrap_or_default()
    }
}

/// Parse a definition document.
pub fn parse_definition(definition: &str) -> Result<Machine, DefinitionError> {
    let root: Value = serde_json::from_str(definition)
        .map_err(|e| DefinitionError(format!("the definition is not valid JSON: {e}")))?;
    parse_machine(&root, QueryLanguage::default())
}

fn query_language(
    object: &Map<String, Value>,
    default: QueryLanguage,
) -> Result<QueryLanguage, DefinitionError> {
    match object.get("QueryLanguage") {
        None => Ok(default),
        Some(Value::String(s)) if s == "JSONPath" => Ok(QueryLanguage::JsonPath),
        Some(Value::String(s)) if s == "JSONata" => Ok(QueryLanguage::Jsonata),
        Some(other) => Err(DefinitionError(format!("unknown QueryLanguage {other}"))),
    }
}

fn parse_machine(root: &Value, default: QueryLanguage) -> Result<Machine, DefinitionError> {
    let object = root
        .as_object()
        .ok_or_else(|| DefinitionError("a state machine must be a JSON object".into()))?;
    let language = query_language(object, default)?;
    let start_at = object
        .get("StartAt")
        .and_then(Value::as_str)
        .ok_or_else(|| DefinitionError("missing StartAt".into()))?
        .to_string();
    let states = object
        .get("States")
        .and_then(Value::as_object)
        .ok_or_else(|| DefinitionError("missing States".into()))?
        .iter()
        .map(|(name, value)| Ok((name.clone(), parse_state(name, value, language)?)))
        .collect::<Result<HashMap<_, _>, DefinitionError>>()?;
    let machine = Machine {
        start_at,
        states,
        timeout_seconds: object.get("TimeoutSeconds").and_then(Value::as_u64),
    };
    check_targets(&machine)?;
    Ok(machine)
}

fn check_targets(machine: &Machine) -> Result<(), DefinitionError> {
    let check = |from: &str, target: &str| {
        if machine.states.contains_key(target) {
            Ok(())
        } else {
            Err(DefinitionError(format!(
                "{from} refers to the state '{target}', which does not exist"
            )))
        }
    };
    check("StartAt", &machine.start_at)?;
    for (name, state) in &machine.states {
        let from = format!("the state '{name}'");
        let default = state.field("Default").and_then(Value::as_str);
        let choices = state
            .field("Choices")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|c| c.get("Next").and_then(Value::as_str));
        for target in state
            .next
            .as_deref()
            .into_iter()
            .chain(default)
            .chain(choices)
            .chain(state.catch.iter().map(|c| c.next.as_str()))
        {
            check(&from, target)?;
        }
    }
    Ok(())
}

fn parse_state(
    name: &str,
    value: &Value,
    machine_language: QueryLanguage,
) -> Result<StateDef, DefinitionError> {
    let bad = |what: &str| DefinitionError(format!("the state '{name}' {what}"));
    let fields = value.as_object().ok_or_else(|| bad("is not an object"))?;
    let kind: StateType = fields
        .get("Type")
        .and_then(Value::as_str)
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| bad("has no known Type"))?;
    let query_language = query_language(fields, machine_language)?;
    let next = fields.get("Next").and_then(Value::as_str).map(String::from);
    let end = fields.get("End").and_then(Value::as_bool).unwrap_or(false);
    if !kind.is_terminal() && kind != StateType::Choice && next.is_none() && !end {
        return Err(bad("needs either Next or End"));
    }
    match kind {
        StateType::Task if !fields.get("Resource").is_some_and(Value::is_string) => {
            return Err(bad("needs a Resource"));
        }
        StateType::Choice
            if !fields
                .get("Choices")
                .and_then(Value::as_array)
                .is_some_and(|c| !c.is_empty() && c.iter().all(|r| r["Next"].is_string())) =>
        {
            return Err(bad("needs a non-empty Choices array whose rules have Next"));
        }
        _ => {}
    }

    let array = |field: &str| -> Result<&[Value], DefinitionError> {
        match fields.get(field) {
            None => Ok(&[]),
            Some(Value::Array(items)) => Ok(items),
            Some(_) => Err(bad(&format!("has a {field} that is not an array"))),
        }
    };
    let retry = array("Retry")?
        .iter()
        .map(|r| Retrier::parse(r).map_err(|e| bad(&format!("has an invalid Retry: {e}"))))
        .collect::<Result<_, _>>()?;
    let catch = array("Catch")?
        .iter()
        .map(|c| {
            let fields = c.as_object().ok_or_else(|| bad("has an invalid Catch"))?;
            Ok(Catcher {
                error_equals: error_equals(c).map_err(|e| bad(&format!("has a Catch: {e}")))?,
                next: c["Next"]
                    .as_str()
                    .ok_or_else(|| bad("has a Catch without Next"))?
                    .to_string(),
                fields: fields.clone(),
            })
        })
        .collect::<Result<_, DefinitionError>>()?;

    let mut unsupported = None;
    // Nested machines default to the enclosing machine's language, not to
    // that of the Parallel or Map state.
    let branches = match kind {
        StateType::Parallel => {
            let branches = array("Branches")?;
            if branches.is_empty() {
                return Err(bad("needs Branches"));
            }
            branches
                .iter()
                .map(|b| parse_machine(b, machine_language))
                .collect::<Result<_, _>>()?
        }
        StateType::Map => {
            let processor = fields
                .get("ItemProcessor")
                .or_else(|| fields.get("Iterator"))
                .ok_or_else(|| bad("needs an ItemProcessor"))?;
            if processor["ProcessorConfig"]["Mode"] == "DISTRIBUTED" {
                unsupported = Some("distributed Map".to_string());
            } else {
                unsupported = fields
                    .keys()
                    .find(|k| {
                        matches!(k.as_str(), "ItemReader" | "ItemBatcher" | "ResultWriter")
                            || k.starts_with("ToleratedFailure")
                    })
                    .map(|k| format!("the Map field {k}"));
            }
            vec![parse_machine(processor, machine_language)?]
        }
        _ => Vec::new(),
    };

    Ok(StateDef {
        name: name.to_string(),
        kind,
        query_language,
        next: if end { None } else { next },
        fields: fields.clone(),
        retry,
        catch,
        branches,
        unsupported,
    })
}

/// The `ErrorEquals` of a retrier or catcher.
pub(crate) fn error_equals(value: &Value) -> Result<Vec<String>, String> {
    value["ErrorEquals"]
        .as_array()
        .filter(|names| !names.is_empty())
        .and_then(|names| {
            names
                .iter()
                .map(|n| n.as_str().map(String::from))
                .collect::<Option<Vec<_>>>()
        })
        .ok_or_else(|| "ErrorEquals must be a non-empty array of strings".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_machines_take_the_machines_language_not_the_states() {
        let machine = parse_definition(
            r#"{"StartAt": "P", "States": {"P": {
                "Type": "Parallel", "QueryLanguage": "JSONata", "End": true,
                "Branches": [{"StartAt": "A", "States": {"A": {"Type": "Succeed"}}}]
            }}}"#,
        )
        .unwrap();
        let parallel = &machine.states["P"];
        assert_eq!(parallel.query_language, QueryLanguage::Jsonata);
        assert_eq!(
            parallel.branches[0].states["A"].query_language,
            QueryLanguage::JsonPath
        );
    }

    #[test]
    fn dangling_targets_are_refused() {
        for states in [
            r#"{"A": {"Type": "Pass", "Next": "Gone"}}"#,
            r#"{"A": {"Type": "Choice", "Choices": [{"Condition": true, "Next": "Gone"}]}}"#,
            r#"{"A": {"Type": "Task", "Resource": "r", "End": true,
                "Catch": [{"ErrorEquals": ["States.ALL"], "Next": "Gone"}]}}"#,
        ] {
            let error = parse_definition(&format!(r#"{{"StartAt": "A", "States": {states}}}"#))
                .unwrap_err();
            assert!(error.0.contains("'Gone'"), "{error}");
        }
    }

    #[test]
    fn distributed_maps_are_marked() {
        let machine = parse_definition(
            r#"{"StartAt": "M", "States": {"M": {"Type": "Map", "End": true, "ItemProcessor": {
                "ProcessorConfig": {"Mode": "DISTRIBUTED"},
                "StartAt": "A", "States": {"A": {"Type": "Succeed"}}}}}}"#,
        )
        .unwrap();
        assert_eq!(
            machine.states["M"].unsupported.as_deref(),
            Some("distributed Map")
        );
    }
}
