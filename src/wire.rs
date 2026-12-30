//! Reading the API's JSON into models, and writing params as JSON.

use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(crate) type Obj = serde_json::Map<String, Value>;

/// Why a value could not be read. `field` is the name without its parents.
#[derive(Debug)]
pub(crate) struct WireError {
    pub field: String,
    /// True when the field was absent or null; false when it had another type.
    pub missing: bool,
}

impl WireError {
    fn missing(field: &str) -> Self {
        Self { field: field.to_owned(), missing: true }
    }

    fn wrong_type() -> Self {
        Self { field: String::new(), missing: false }
    }

    /// Names the field, unless a field further in already did.
    fn within(mut self, field: &str) -> Self {
        if self.field.is_empty() {
            self.field = field.to_owned();
        }
        self
    }
}

/// What a resource may read beside itself: the document's `included` resources.
/// Resources inside another one get [`Doc::none`].
pub(crate) struct Doc<'a> {
    pub included: &'a [Value],
}

impl Doc<'_> {
    pub(crate) fn none() -> Self {
        Self { included: &[] }
    }
}

pub(crate) trait FromWire: Sized {
    /// Reading an empty object gives each nested field its own empty value.
    fn empty() -> Result<Self, WireError> {
        Self::from_wire(&Value::Object(Obj::new()), &Doc::none())
    }

    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError>;
}

pub(crate) trait ToWire {
    fn to_wire(&self) -> Value;
}

pub(crate) fn object(v: &Value) -> Result<&Obj, WireError> {
    v.as_object().ok_or_else(WireError::wrong_type)
}

/// The `attributes` of a resource, or an empty object when it has none.
pub(crate) fn attributes(resource: &Obj) -> &Obj {
    static EMPTY: OnceLock<Obj> = OnceLock::new();
    resource.get("attributes").and_then(Value::as_object).unwrap_or_else(|| EMPTY.get_or_init(Obj::new))
}

/// The `meta` a resource carries itself, or an empty object when it has none.
pub(crate) fn own_meta(resource: &Obj) -> &Obj {
    static EMPTY: OnceLock<Obj> = OnceLock::new();
    resource.get("meta").and_then(Value::as_object).unwrap_or_else(|| EMPTY.get_or_init(Obj::new))
}

/// Every resource needs its own id, even when it has no attributes.
pub(crate) fn resource_id(o: &Obj) -> Result<String, WireError> {
    opt(o, "id")?.ok_or_else(|| WireError::missing("id"))
}

/// A field the API always sends. An older server may leave it out or send null.
pub(crate) fn req<T: FromWire>(o: &Obj, key: &str) -> Result<T, WireError> {
    match opt(o, key)? {
        Some(value) => Ok(value),
        None => T::empty(),
    }
}

/// A field that may be absent or null.
pub(crate) fn opt<T: FromWire>(o: &Obj, key: &str) -> Result<Option<T>, WireError> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => T::from_wire(v, &Doc::none()).map(Some).map_err(|e| e.within(key)),
    }
}

fn related<'a>(resource: &'a Obj, name: &str) -> Option<&'a Value> {
    resource.get("relationships")?.get(name)?.get("data")
}

fn included<'a, T: FromWire>(link: &Value, doc: &Doc<'a>) -> Result<Option<T>, WireError> {
    let found =
        doc.included.iter().find(|item| item.get("type") == link.get("type") && item.get("id") == link.get("id"));
    found.map(|item| T::from_wire(item, &Doc::none())).transpose()
}

/// The related resources the document carries in `included`, in the order the
/// relationship lists them. One that is only linked, not included, is left out.
pub(crate) fn related_many<T: FromWire>(resource: &Obj, name: &str, doc: &Doc<'_>) -> Result<Vec<T>, WireError> {
    let mut found = Vec::new();
    for link in related(resource, name).and_then(Value::as_array).into_iter().flatten() {
        found.extend(included(link, doc)?);
    }
    Ok(found)
}

pub(crate) fn related_one<T: FromWire>(resource: &Obj, name: &str, doc: &Doc<'_>) -> Result<Option<Box<T>>, WireError> {
    match related(resource, name) {
        Some(link) if link.is_object() => Ok(included(link, doc)?.map(Box::new)),
        _ => Ok(None),
    }
}

pub(crate) fn text(v: &Value) -> Result<&str, WireError> {
    v.as_str().ok_or_else(WireError::wrong_type)
}

impl FromWire for String {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        text(v).map(str::to_owned)
    }
}

// The API writes a whole number sometimes as `4.0` and a number sometimes as text.
// These reads take either form, as the PHP SDK's casts do.

impl FromWire for i64 {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        match v {
            Value::Number(n) => n
                .as_i64()
                .or_else(|| n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 9e15).map(|f| f as i64))
                .ok_or_else(WireError::wrong_type),
            Value::String(s) => s.parse().map_err(|_| WireError::wrong_type()),
            _ => Err(WireError::wrong_type()),
        }
    }
}

impl FromWire for f64 {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        match v {
            Value::Number(n) => n.as_f64().ok_or_else(WireError::wrong_type),
            Value::String(s) => s.parse().map_err(|_| WireError::wrong_type()),
            _ => Err(WireError::wrong_type()),
        }
    }
}

impl FromWire for bool {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        v.as_bool().ok_or_else(WireError::wrong_type)
    }
}

impl FromWire for Value {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        Ok(v.clone())
    }
}

impl FromWire for Obj {
    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {
        object(v).cloned()
    }
}

impl<T: FromWire> FromWire for Option<T> {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        if v.is_null() {
            Ok(None)
        } else {
            T::from_wire(v, doc).map(Some)
        }
    }
}

impl<T: FromWire> FromWire for Vec<T> {
    fn empty() -> Result<Self, WireError> {
        Ok(Self::default())
    }

    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        v.as_array().ok_or_else(WireError::wrong_type)?.iter().map(|item| T::from_wire(item, doc)).collect()
    }
}

impl<T: FromWire> FromWire for BTreeMap<String, T> {
    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {
        object(v)?.iter().map(|(k, item)| Ok((k.clone(), T::from_wire(item, doc)?))).collect()
    }
}

impl ToWire for String {
    fn to_wire(&self) -> Value {
        Value::String(self.clone())
    }
}

impl ToWire for i64 {
    fn to_wire(&self) -> Value {
        Value::from(*self)
    }
}

impl ToWire for f64 {
    fn to_wire(&self) -> Value {
        Value::from(*self)
    }
}

impl ToWire for bool {
    fn to_wire(&self) -> Value {
        Value::Bool(*self)
    }
}

impl ToWire for Value {
    fn to_wire(&self) -> Value {
        self.clone()
    }
}

impl ToWire for Obj {
    fn to_wire(&self) -> Value {
        Value::Object(self.clone())
    }
}

impl<T: ToWire> ToWire for Option<T> {
    fn to_wire(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToWire::to_wire)
    }
}

impl<T: ToWire> ToWire for Vec<T> {
    fn to_wire(&self) -> Value {
        Value::Array(self.iter().map(ToWire::to_wire).collect())
    }
}

impl<T: ToWire> ToWire for BTreeMap<String, T> {
    fn to_wire(&self) -> Value {
        Value::Object(self.iter().map(|(k, v)| (k.clone(), v.to_wire())).collect())
    }
}

/// A query parameter's value as the API reads it.
pub(crate) fn query_value(value: &impl std::fmt::Display) -> String {
    value.to_string()
}

/// A list the API reads as one query value, its items joined by commas.
pub(crate) fn query_list(items: &[impl std::fmt::Display]) -> String {
    items.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

/// A boolean query parameter: the API reads `1` and `0`, and refuses `true` and `false`.
pub(crate) fn query_bool(value: &bool) -> String {
    if *value { "1" } else { "0" }.to_owned()
}

/// Percent-encodes a path parameter or a query part: everything but
/// `A-Z a-z 0-9 - _ . ~`, so an id can never add a path segment or a query.
pub(crate) fn enc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
