//! Fails when openapi/v1.json or names.json moves ahead of the SDK.

use crate::generated::models::MODELS;
use crate::generated::resources::OPERATIONS;
use crate::ApiErrorKind;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

fn read(file: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn spec() -> Value {
    read("openapi/v1.json")
}

fn schemas(spec: &Value) -> &Map<String, Value> {
    spec["components"]["schemas"].as_object().expect("the spec has component schemas")
}

fn properties(schema: &Value) -> impl Iterator<Item = (&String, &Value)> {
    schema.get("properties").and_then(Value::as_object).into_iter().flatten()
}

fn required(schema: &Value) -> Vec<&str> {
    schema.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
}

/// The schema without its null: the one other option of an `anyOf`, or the one other type.
fn without_null(schema: &Value) -> Value {
    if let Some(options) = schema.get("anyOf").and_then(Value::as_array) {
        return options.iter().find(|option| option.get("type") != Some(&json!("null"))).cloned().unwrap_or(json!({}));
    }
    match schema.get("type").and_then(Value::as_array) {
        Some(types) => {
            let mut plain = schema.clone();
            plain["type"] = types.iter().find(|kind| *kind != "null").cloned().unwrap_or(Value::Null);
            plain
        }
        None => schema.clone(),
    }
}

fn nullable(schema: &Value) -> bool {
    let in_types = schema.get("type").and_then(Value::as_array).is_some_and(|types| types.contains(&json!("null")));
    let mut options = schema.get("anyOf").and_then(Value::as_array).into_iter().flatten();
    in_types || options.any(|option| option.get("type") == Some(&json!("null")))
}

/// How a sample fills a string that has an example in the spec.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    /// By type only.
    ByType,
    /// With the spec's own first example.
    ByExample,
}

/// A value the schema allows: every property filled by its type, an enum by its first
/// value, a `$ref` followed, a nullable value filled as its type.
fn sample(schema: &Value, schemas: &Map<String, Value>, fill: Fill) -> Value {
    let schema = without_null(schema);
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap_or_default();
        return sample(&schemas[name], schemas, fill);
    }
    if let Some(constant) = schema.get("const") {
        return constant.clone();
    }
    let values = schema.get("enum").and_then(Value::as_array);
    if let Some(first) = values.and_then(|values| values.iter().find(|value| !value.is_null())) {
        return first.clone();
    }
    let has_fields = schema.get("properties").is_some() || schema.get("additionalProperties").is_some();
    match schema.get("type").and_then(Value::as_str) {
        Some("string") => {
            let example = schema.get("examples").and_then(|examples| examples.get(0));
            let example = example.filter(|example| example.is_string() && fill == Fill::ByExample);
            example.cloned().unwrap_or(json!("text"))
        }
        Some("integer") => json!(1),
        Some("number") => json!(1.5),
        Some("boolean") => json!(true),
        Some("array") => json!([sample(schema.get("items").unwrap_or(&json!({})), schemas, fill)]),
        Some("object") | None if has_fields => {
            let filled = properties(&schema).map(|(key, property)| (key.clone(), sample(property, schemas, fill)));
            let mut object: Map<String, Value> = filled.collect();
            if let Some(extra) = schema.get("additionalProperties").filter(|extra| extra.is_object()) {
                object.insert("any_key".to_owned(), sample(extra, schemas, fill));
            }
            Value::Object(object)
        }
        Some("object") => json!({}),
        _ => json!("text"),
    }
}

/// A full sample of a component schema, with this id.
pub(super) fn sample_of(schema: &str, id: &str) -> Value {
    let spec = spec();
    let mut sample = sample(&schemas(&spec)[schema], schemas(&spec), Fill::ByType);
    sample["id"] = json!(id);
    sample
}

/// Whether a schema is a JSON:API resource: an `id` with `attributes`.
fn is_resource(schema: &Value) -> bool {
    schema["properties"].get("id").is_some() && schema["properties"].get("attributes").is_some()
}

/// Whether a property is the constant `type` of a plain object, which is not a field.
fn is_type_tag(key: &str, property: &Value) -> bool {
    key == "type" && property.get("const").is_some()
}

/// The schema of a resource's `attributes`, which the spec writes in place or names by `$ref`.
fn attributes_of<'a>(schema: &'a Value, schemas: &'a Map<String, Value>) -> &'a Value {
    let attributes = &schema["properties"]["attributes"];
    match attributes.get("$ref").and_then(Value::as_str) {
        Some(reference) => &schemas[reference.rsplit('/').next().unwrap_or_default()],
        None => attributes,
    }
}

/// The wire names a model must read for its schema, as MODELS writes them.
fn wire_names(schema: &Value, schemas: &Map<String, Value>) -> BTreeSet<String> {
    if !is_resource(schema) {
        let fields = properties(schema).filter(|(key, property)| !is_type_tag(key, property));
        return fields.map(|(key, _)| key.clone()).collect();
    }
    let mut names = BTreeSet::from(["id".to_owned()]);
    names.extend(properties(attributes_of(schema, schemas)).map(|(key, _)| key.clone()));
    names.extend(properties(&schema["properties"]["relationships"]).map(|(key, _)| format!("relationships.{key}")));
    names.extend(properties(&schema["properties"]["meta"]).map(|(key, _)| format!("meta.{key}")));
    names
}

#[test]
fn every_operation_of_the_spec_and_of_names_json_is_in_the_sdk() {
    let spec = spec();
    let mut in_spec = BTreeSet::new();
    for (path, item) in spec["paths"].as_object().expect("the spec has paths") {
        for (method, operation) in item.as_object().expect("a path is an object") {
            if ["get", "post", "put", "patch", "delete"].contains(&method.as_str()) {
                let id = operation["operationId"].as_str().expect("an operation has an id").to_owned();
                let path = path.strip_prefix("/v1").expect("every path starts with /v1").to_owned();
                in_spec.insert((id, method.to_uppercase(), path));
            }
        }
    }
    let plain =
        |(id, method, path, _): &(&str, &str, &str, &str)| ((*id).to_owned(), (*method).to_owned(), (*path).to_owned());
    let in_sdk: BTreeSet<_> = OPERATIONS.iter().map(plain).collect();
    assert_eq!(in_sdk.len(), OPERATIONS.len(), "OPERATIONS lists an operation twice");
    let ahead: Vec<_> = in_spec.difference(&in_sdk).collect();
    let behind: Vec<_> = in_sdk.difference(&in_spec).collect();
    assert!(ahead.is_empty(), "in openapi/v1.json but not in the SDK; run scripts/generate.py: {ahead:?}");
    assert!(behind.is_empty(), "in the SDK but not in openapi/v1.json; run scripts/generate.py: {behind:?}");

    let row =
        |id: &str, method: &str, path: &str, name: String| (id.to_owned(), method.to_owned(), path.to_owned(), name);
    let names = read("names.json");
    let rows = names.as_array().expect("names.json is a list").iter();
    let in_names: BTreeSet<_> = rows
        .map(|entry| {
            let text = |key: &str| entry[key].as_str().unwrap_or_else(|| panic!("a names.json row has no `{key}`"));
            let name = format!("{}.{}", text("resource"), text("method"));
            row(text("operation_id"), text("http_method"), text("path"), name)
        })
        .collect();
    let in_sdk: BTreeSet<_> =
        OPERATIONS.iter().map(|(id, method, path, name)| row(id, method, path, (*name).to_owned())).collect();
    let ahead: Vec<_> = in_names.difference(&in_sdk).collect();
    let behind: Vec<_> = in_sdk.difference(&in_names).collect();
    assert!(ahead.is_empty(), "in names.json but not in the SDK; run scripts/generate.py: {ahead:?}");
    assert!(behind.is_empty(), "in the SDK but not in names.json; run scripts/generate.py: {behind:?}");
}

/// The name without its case and its `_`: `dailyRows` and `daily_rows` are the same.
/// A name that is a Rust keyword is written `r#move`, and is the same as `move`.
fn folded(name: &str) -> String {
    name.trim_start_matches("r#").chars().filter(|c| *c != '_').flat_map(char::to_lowercase).collect()
}

/// Every `pub fn` of every `impl Resource<'_>` block in these sources, by resource.
fn methods_in(sources: &[&str]) -> BTreeMap<String, BTreeSet<String>> {
    let mut methods: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for source in sources {
        let mut resource = None;
        for line in source.lines() {
            if let Some(header) = line.strip_prefix("impl") {
                let name = header.trim_start_matches("<'a>").trim_start();
                resource = name.split_once('<').map(|(name, _)| folded(name));
            } else if line.starts_with('}') {
                resource = None;
            } else if let Some(resource) = &resource {
                let declared = line.trim_start().strip_prefix("pub ").map(|rest| rest.trim_start_matches("async "));
                let name =
                    declared.and_then(|rest| rest.strip_prefix("fn ")).and_then(|rest| rest.split(['(', '<']).next());
                if let Some(name) = name {
                    methods.entry(resource.clone()).or_default().insert(folded(name));
                }
            }
        }
    }
    methods
}

/// names.json has the PHP SDK's names. Each is a method of its resource in the generated code.
#[test]
fn every_named_method_is_written() {
    let methods = methods_in(&[include_str!("../generated/resources.rs")]);
    let mut missing = Vec::new();
    for (id, _, _, name) in OPERATIONS {
        let (resource, method) = name.split_once('.').expect("a name is resource.method");
        if !methods.get(&folded(resource)).is_some_and(|written| written.contains(&folded(method))) {
            missing.push(format!("{name} ({id})"));
        }
    }
    assert!(missing.is_empty(), "named in names.json but not written: {missing:?}");
}

#[test]
fn every_property_of_every_schema_is_read() {
    let spec = spec();
    let mut differences = Vec::new();
    for (name, read, _) in MODELS {
        let schema = schemas(&spec).get(*name).unwrap_or_else(|| panic!("MODELS names {name}, which the spec has not"));
        let read: BTreeSet<String> = read.iter().map(|key| (*key).to_owned()).collect();
        let wanted = wire_names(schema, schemas(&spec));
        for key in wanted.difference(&read) {
            differences.push(format!("{name}: the spec has `{key}`, the model does not read it"));
        }
        for key in read.difference(&wanted) {
            differences.push(format!("{name}: the model reads `{key}`, the spec has not got it"));
        }
    }
    assert!(differences.is_empty(), "run scripts/generate.py:\n{}", differences.join("\n"));
}

/// Every schema a 2xx answer carries in `data` has a model.
#[test]
fn every_resource_an_answer_carries_has_a_model() {
    let spec = spec();
    let known: BTreeSet<&str> = MODELS.iter().map(|(name, _, _)| *name).collect();
    let mut missing = BTreeSet::new();
    for item in spec["paths"].as_object().expect("the spec has paths").values() {
        for operation in item.as_object().expect("a path is an object").values() {
            let answers = operation.get("responses").and_then(Value::as_object).into_iter().flatten();
            for (_, answer) in answers.filter(|(status, _)| status.starts_with('2')) {
                for (_, body) in answer.get("content").and_then(Value::as_object).into_iter().flatten() {
                    let data = &body["schema"]["properties"]["data"];
                    let reference = data.get("$ref").or_else(|| data["items"].get("$ref")).and_then(Value::as_str);
                    if let Some(name) = reference.and_then(|reference| reference.rsplit('/').next()) {
                        if !known.contains(name) {
                            missing.insert(name.to_owned());
                        }
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "answers carry these schemas, but no model reads them: {missing:?}");
}

#[test]
fn every_model_reads_a_sample_of_its_schema() {
    let spec = spec();
    let schemas = schemas(&spec);
    let mut failures = Vec::new();
    for (name, _, decode) in MODELS {
        let whole = sample(&schemas[*name], schemas, Fill::ByType);
        if let Err(error) = decode(&whole) {
            failures.push(format!("{name}: a full sample is refused at `{}`: {whole}", error.field));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_required_field_left_out_or_null_is_a_missing_field_naming_it() {
    let spec = spec();
    let schemas = schemas(&spec);
    let mut failures = Vec::new();
    let mut checked = 0;
    for (name, _, decode) in MODELS {
        let schema = &schemas[*name];
        let whole = sample(schema, schemas, Fill::ByType);
        // A resource's fields are its `id`, its attributes and its own meta; a plain object's are its properties.
        let resource = is_resource(schema);
        let (owner, inside) =
            if resource { (attributes_of(schema, schemas), Some("attributes")) } else { (schema, None) };
        let always_sent = |key: &&str| {
            let property = &owner["properties"][*key];
            !nullable(property) && (resource || !is_type_tag(key, property))
        };
        let mut fields: Vec<(&str, Option<&str>)> =
            required(owner).into_iter().filter(always_sent).map(|key| (key, inside)).collect();
        if resource {
            fields.push(("id", None));
            // The meta a resource carries itself, when the spec says it is always there.
            let meta = &schema["properties"]["meta"];
            if required(schema).contains(&"meta") {
                let always = required(meta).into_iter().filter(|key| !nullable(&meta["properties"][*key]));
                fields.extend(always.map(|key| (key, Some("meta"))));
            }
        }
        for (key, inside) in fields {
            for null in [false, true] {
                let mut broken = whole.clone();
                let holder = match inside {
                    Some(inside) => &mut broken[inside],
                    None => &mut broken,
                };
                let holder = holder.as_object_mut().expect("a sample is an object");
                if null {
                    holder.insert(key.to_owned(), Value::Null);
                } else {
                    holder.remove(key);
                }
                checked += 1;
                let how = if null { "null" } else { "left out" };
                match decode(&broken) {
                    Err(error) if error.missing && error.field == key => {}
                    Err(error) => {
                        let (field, missing) = (error.field, error.missing);
                        failures.push(format!("{name}: `{key}` {how} is reported as `{field}` (missing: {missing})"));
                    }
                    Ok(_) => failures.push(format!("{name}: `{key}` {how} is accepted")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked > 0, "no required field was checked");
}

/// The spec's own examples have signed URLs in them; a model's `Debug` must not print
/// the signature.
#[test]
fn no_model_prints_the_signature_of_a_presigned_url() {
    let spec = spec();
    let schemas = schemas(&spec);
    let mut signed = 0;
    for (name, _, decode) in MODELS {
        let whole = sample(&schemas[*name], schemas, Fill::ByExample);
        signed += usize::from(whole.to_string().contains("X-Amz-Signature"));
        let shown = decode(&whole);
        let shown =
            shown.unwrap_or_else(|error| panic!("{name}: the spec's examples are refused at `{}`", error.field));
        assert!(!shown.contains("X-Amz-Signature"), "{name} prints a signature in Debug: {shown}");
    }
    assert!(signed > 0, "no example of the spec has a signed URL any more; this test checks nothing");
}

#[test]
fn the_error_kinds_are_the_codes_of_the_spec() {
    let spec = spec();
    let codes = &schemas(&spec)["ApiError"]["properties"]["errors"]["items"]["properties"]["code"]["enum"];
    let codes = codes.as_array().expect("ApiError has a code enum");
    let in_spec: BTreeSet<&str> = codes.iter().filter_map(Value::as_str).collect();
    let in_sdk: BTreeSet<&str> = ApiErrorKind::ALL.iter().map(|(code, _)| *code).collect();
    assert_eq!(in_sdk, in_spec);
    assert_eq!(ApiErrorKind::ALL.len(), in_spec.len(), "a code is listed twice");
    for (code, kind) in ApiErrorKind::ALL {
        assert_eq!(kind.as_str(), *code);
    }
    assert_eq!(ApiErrorKind::Unknown.as_str(), "unknown");
}

/// The body of `pub struct <name>` in the generated sources.
fn struct_body<'a>(sources: &[&'a str], name: &str) -> Option<&'a str> {
    let opening = format!("pub struct {name} {{\n");
    sources.iter().find_map(|source| {
        let start = source.find(&opening)? + opening.len();
        Some(&source[start..start + source[start..].find("\n}")?])
    })
}

/// A credential is told by api.json's mark, in a request as in an answer, and a field's
/// name says nothing: a marked field is a `Secret`, and no unmarked text field is one.
#[test]
fn a_field_is_a_secret_exactly_when_api_json_marks_it() {
    let sources = [include_str!("../generated/models.rs"), include_str!("../generated/params.rs")];
    let api = read("api.json");
    let mut marked = BTreeSet::new();
    for schema in api["schemas"].as_array().expect("api.json has schemas") {
        let name = schema["name"].as_str().expect("a schema has a name");
        let stem = ["Resource", "Data", "Request"].iter().find_map(|ending| name.strip_suffix(ending)).unwrap_or(name);
        let fields = schema["fields"].as_array().map(Vec::as_slice).unwrap_or_default();
        let attributes = fields.iter().find(|field| field["name"] == "attributes");
        let attributes = attributes.and_then(|field| field["fields"].as_array()).map(Vec::as_slice).unwrap_or_default();
        for field in fields.iter().chain(attributes).filter(|field| field["kind"] == "string") {
            let key = field["name"].as_str().expect("a field has a name");
            let body = struct_body(&sources, stem).or_else(|| struct_body(&sources, &format!("{stem}Input")));
            let Some(body) = body else { continue };
            let Some(line) = body.lines().find(|line| line.trim_start().starts_with(&format!("pub {key}: "))) else {
                continue;
            };
            let is_secret = field["secret"] == true;
            assert_eq!(line.contains("crate::Secret"), is_secret, "{name}.{key} is written as `{}`", line.trim());
            if is_secret {
                marked.insert(format!("{name}.{key}"));
            }
        }
    }
    for known in ["CreateMeetingBridgeData.meeting_url", "StoreLiveEventRequest.meeting_url", "CreateImportData.url"] {
        assert!(marked.contains(known), "{known} was not checked; {marked:?}");
    }
}

/// A dry run has the call's own name and `_dry_run`, and nothing has a second name.
#[test]
fn every_dry_run_is_the_calls_name_and_dry_run() {
    let methods = methods_in(&[include_str!("../generated/resources.rs")]);
    let api = read("api.json");
    let mut dry_runs = BTreeSet::new();
    for operation in api["operations"].as_array().expect("api.json has operations") {
        if operation["dry_run"] == true {
            let name = |key: &str| folded(operation[key].as_str().expect("an operation has names"));
            dry_runs.insert((name("resource"), format!("{}dryrun", name("method"))));
        }
    }
    assert!(!dry_runs.is_empty(), "no operation of api.json has a dry run any more; this test checks nothing");
    let written: BTreeSet<(String, String)> = methods
        .iter()
        .flat_map(|(resource, names)| names.iter().map(move |name| (resource.clone(), name.clone())))
        .filter(|(_, name)| name.ends_with("dryrun") || name.starts_with("preview"))
        .collect();
    assert_eq!(written, dry_runs);
}
