//! The JSON Schema of the Task object, which `list`, `show` and `new` print.

/// JSON Schema (draft 2020-12) of the Task object. `subtasks` and `attachments` are output only.
pub(crate) const TASK: &str = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Task",
  "type": "object",
  "properties": {
    "id": { "type": "string", "pattern": "^[a-z2-7]{12}$", "description": "Item ID" },
    "title": { "type": "string" },
    "description": { "type": "string" },
    "priority": { "type": "integer", "minimum": 1, "maximum": 4, "description": "1 is highest" },
    "tags": { "type": "array", "items": { "type": "string" } },
    "due": { "type": ["string", "null"], "description": "YYYY-MM-DD, or YYYY-MM-DDTHH:MM+HH:MM" },
    "parent": { "type": ["string", "null"], "description": "Item ID of the Parent" },
    "blocked-by": { "type": "array", "items": { "type": "string" }, "description": "Item IDs of the Blockers" },
    "subtasks": { "type": "array", "items": { "type": "string" }, "description": "Item IDs, output only" },
    "attachments": { "type": "array", "items": { "type": "string" }, "description": "Absolute paths of the Images and Videos the Description shows that exist on this Device, in order; output only" }
  },
  "required": ["id", "title", "description", "priority", "tags", "due", "parent", "blocked-by"],
  "additionalProperties": false
}
"##;

/// Checks `value` against the keywords [`TASK`] uses: `type`, `properties`,
/// `required`, `additionalProperties`, `items`, `minimum`, `maximum`.
#[cfg(test)]
pub(crate) fn conforms(value: &penta_base::json::Value, schema: &penta_base::json::Value) -> bool {
    use penta_base::json::Value;
    let type_ok = |name: &str| match (name, value) {
        ("object", Value::Object(_))
        | ("array", Value::Array(_))
        | ("string", Value::String(_))
        | ("null", Value::Null) => true,
        ("integer", Value::Number(n)) => n.fract() == 0.0,
        _ => false,
    };
    let in_range = |key: &str, ok: fn(f64, f64) -> bool| {
        let bound = schema.get(key).and_then(Value::as_f64);
        bound.is_none_or(|b| value.as_f64().is_some_and(|n| ok(n, b)))
    };
    let types_ok = match schema.get("type") {
        Some(Value::String(t)) => type_ok(t),
        Some(Value::Array(ts)) => ts.iter().filter_map(Value::as_str).any(type_ok),
        _ => true,
    };
    let required_ok = (schema
        .get("required")
        .and_then(Value::as_array)
        .unwrap_or(&[]))
    .iter()
    .filter_map(Value::as_str)
    .all(|key| value.get(key).is_some());
    let properties = schema.get("properties").and_then(Value::as_object);
    let members_ok = value.as_object().is_none_or(|object| {
        object
            .iter()
            .all(|(key, member)| match properties.and_then(|p| p.get(key)) {
                Some(sub) => conforms(member, sub),
                None => schema.get("additionalProperties") != Some(&Value::Bool(false)),
            })
    });
    let items_ok = match (value.as_array(), schema.get("items")) {
        (Some(items), Some(sub)) => items.iter().all(|i| conforms(i, sub)),
        _ => true,
    };
    types_ok
        && required_ok
        && members_ok
        && items_ok
        && in_range("minimum", |n, b| n >= b)
        && in_range("maximum", |n, b| n <= b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_base::json::parse;

    fn schema() -> penta_base::json::Value {
        parse(TASK).unwrap()
    }

    #[test]
    fn the_schema_is_valid_json_that_rejects_what_is_not_a_task() {
        let task = r#"{"id":"abcdefghijkl","title":"t","description":"","priority":4,
            "tags":[],"due":null,"parent":null,"blocked-by":[]}"#;
        assert!(conforms(&parse(task).unwrap(), &schema()));
        for bad in [
            r#"[]"#,
            r#"{"id":"a"}"#,
            &task.replace(r#""priority":4"#, r#""priority":5"#),
            &task.replace(r#""priority":4"#, r#""priority":"4""#),
            &task.replace(r#""tags":[]"#, r#""tags":[1]"#),
            &task.replace(r#""blocked-by":[]"#, r#""blocked-by":[],"x":1"#),
        ] {
            assert!(!conforms(&parse(bad).unwrap(), &schema()), "{bad}");
        }
    }
}
