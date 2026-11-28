//! The JSON Schema of every message, written by `just gen`.

use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};

use crate::jsonrpc::UnsupportedProtocolVersionData;
use crate::method::METHODS;

/// Builds one schema whose root is any message and whose `$defs` hold every part of one.
#[must_use]
pub fn document() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    let mut defs = Map::new();
    let mut messages = Vec::new();
    for method in METHODS {
        let name = type_name(method.name);

        let mut request = (method.request_schema)(&mut generator).to_value();
        // `method` is any string in Rust, so pin it to this method's name.
        request["properties"]["method"] = json!({ "const": method.name });
        // The shared description is about Rust generics, which a schema reader does not see.
        request["description"] = json!(format!("A `{}` request.", method.name));

        let mut response = (method.response_schema)(&mut generator).to_value();
        response["description"] = json!(format!("The response to a `{}` request.", method.name));

        for (suffix, schema) in [("Request", request), ("Response", response)] {
            messages.push(json!({ "$ref": format!("#/$defs/{name}{suffix}") }));
            defs.insert(format!("{name}{suffix}"), schema);
        }
    }
    // No response refers to this one, since `data` is any JSON.
    generator.subschema_for::<UnsupportedProtocolVersionData>();
    defs.extend(generator.take_definitions(true));

    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Message",
        // A response names no method, so it can match the response of more than one.
        "anyOf": messages,
        "$defs": defs,
    })
}

/// Turns a method name such as `pages/ingest` into a type name such as `PagesIngest`.
fn type_name(method: &str) -> String {
    method
        .split('/')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Collects every `$ref` in `value`.
    fn refs(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(object) => {
                if let Some(Value::String(target)) = object.get("$ref") {
                    found.push(target.clone());
                }
                object.values().for_each(|child| refs(child, found));
            }
            Value::Array(items) => items.iter().for_each(|child| refs(child, found)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    #[test]
    fn defines_the_request_and_response_of_every_method() {
        // Act
        let document = document();

        // Assert
        for method in METHODS {
            let name = type_name(method.name);
            assert!(
                document["$defs"][format!("{name}Request")].is_object(),
                "{name}Request"
            );
            assert!(
                document["$defs"][format!("{name}Response")].is_object(),
                "{name}Response"
            );
        }
    }

    #[test]
    fn pins_each_request_to_its_method_name() {
        // Act
        let document = document();

        // Assert
        let method = &document["$defs"]["PagesIngestRequest"]["properties"]["method"];
        assert_eq!(method, &json!({ "const": "pages/ingest" }));
    }

    #[test]
    fn lets_a_message_match_the_responses_of_several_methods() {
        // Act
        let document = document();

        // Assert
        assert!(document["anyOf"].is_array());
        assert!(document.get("oneOf").is_none());
    }

    #[test]
    fn forbids_the_other_member_in_each_outcome_of_a_response() {
        // Act
        let document = document();

        // Assert
        let outcomes = &document["$defs"]["PagesIngestResponse"]["oneOf"];
        assert_eq!(outcomes[0]["required"], json!(["result"]));
        assert_eq!(outcomes[0]["not"], json!({ "required": ["error"] }));
        assert_eq!(outcomes[1]["required"], json!(["error"]));
        assert_eq!(outcomes[1]["not"], json!({ "required": ["result"] }));
    }

    #[test]
    fn requires_the_id_of_a_response() {
        // Act
        let document = document();

        // Assert
        let required = document["$defs"]["PagesIngestResponse"]["required"]
            .as_array()
            .unwrap();
        assert!(required.contains(&json!("id")), "{required:?}");
    }

    #[test]
    fn allows_a_null_id_in_a_response() {
        // Act
        let document = document();

        // Assert
        let id = &document["$defs"]["PagesIngestResponse"]["properties"]["id"]["anyOf"];
        assert!(
            id.as_array().unwrap().contains(&json!({ "type": "null" })),
            "{id}"
        );
    }

    #[test]
    fn resolves_every_reference_within_the_document() {
        // Arrange
        let document = document();
        let mut found = Vec::new();
        refs(&document, &mut found);

        // Act
        let dangling: Vec<_> = found
            .iter()
            .filter(|target| {
                let name = target.strip_prefix("#/$defs/").unwrap_or(target);
                document["$defs"].get(name).is_none()
            })
            .collect();

        // Assert
        assert!(dangling.is_empty(), "{dangling:?}");
    }

    #[test]
    fn names_a_type_after_each_part_of_a_method() {
        // Act
        let actual = type_name("pages/ingest");

        // Assert
        assert_eq!(actual, "PagesIngest");
    }
}
