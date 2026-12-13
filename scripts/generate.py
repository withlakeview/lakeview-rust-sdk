#!/usr/bin/env python3
"""Writes src/generated/ from openapi/v1.json and names.json.

    scripts/generate.py           # write the files
    scripts/generate.py --check   # exit 1 when a file on disk differs

Every model, params struct and plain operation method is written here, so a new
field or operation in the spec arrives by running this again. The operations in
HAND are written by hand in src/ (uploads, exports, waiting, multipart forms);
they are still listed in OPERATIONS so the coverage test sees them.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = json.loads((ROOT / "openapi/v1.json").read_text())
NAMES = json.loads((ROOT / "names.json").read_text())
SCHEMAS = SPEC["components"]["schemas"]

# Operations whose method is written by hand, with the file that holds it.
HAND = {
    "v1.uploads.store": "uploads.rs",
    "v1.uploads.finalize": "uploads.rs",
    "v1.uploads.resume": "uploads.rs",
    "v1.videos.audio-track-uploads.store": "uploads.rs",
    "v1.videos.audio-track-uploads.finalize": "uploads.rs",
    "v1.exports.store": "exports.rs",
    "v1.exports.show": "exports.rs",
    "v1.operations.show": "operations.rs",
    "v1.videos.assets.store": "extras.rs",
    "v1.assets.update": "extras.rs",
}

# Models made from a whole response document that has no `data` resource.
DOC_MODELS = {"v1.videos.export": "ExportManifest", "v1.search": "SearchResults"}

# Document `meta` keys that are read with a type made elsewhere.
META_TYPES = {("ExportOperation", "manifest"): "ExportManifest"}

# Fields the spec leaves untyped, read with a type written by hand.
FIELD_TYPES = {
    ("ExportManifest", "objects"): "Vec<crate::ExportObject>",
    # The spec describes the result of processing a Video, but each type of Operation has
    # its own, so it is read as it comes (the PHP SDK does the same).
    ("Operation", "result"): "serde_json::Map<String, serde_json::Value>",
}

# Fields that hold a credential: `Debug` must not print them.
SECRET = re.compile(r"(^|_)(secret|stream_key|token|api_key|plain_text_token|password|signing_secret)$")
# `claude_mcp_add` is a command line with the token in it, and `claim_url` hands over the account.
SECRET_FIELDS = {
    ("TestAccount", "claude_mcp_add"), ("TestAccount", "claim_url"),
    # Playback addresses with the viewer's token in their path: whoever has one can watch.
    ("LivePlayback", "master_url"), ("Playback", "playlist_url"), ("Playback", "storyboard_url"),
    ("Playback", "chapters_url"), ("Playback", "chapters_json_url"),
    # A link shown only when it is made, with the secret that opens it, and the pass a host's player trades in.
    ("CreatedWatchLink", "url"), ("CreatedFolderShareLink", "url"), ("LiveHostPreviewGrant", "grant"),
    # A link that lets its holder into a Live Event as that person, or backstage in its Studio.
    ("AddedLiveEventRegistration", "join_url"), ("StudioGuestLink", "url"),
}
# Fields that hold a presigned URL: `Debug` must not print its query string. A field
# whose example in the spec carries a signature is one too.
PRESIGNED_OWNERS = re.compile(r"^UploadSessionPresignedUrl$")
SIGNATURE = "X-Amz-Signature"
# The live playback address that carries the viewer's token in its query string.
PRESIGNED_FIELDS = {("LivePlayback", "whep_url")}

# A Folder's id. The API writes it as a string where it names the Folder itself and as
# a whole number where another record points at it. Here it is a `String` everywhere,
# so an id read from one answer goes into the next call as it is.
FOLDER_IDS = {"folder_id", "parent_id"}

# Writes that take the caller's own idempotency key, as the PHP SDK offers. Each sends
# exactly one request, so one key can never be used for two different writes.
OWN_IDEMPOTENCY_KEY = {"v1.live-streams.store", "v1.screenings.store"}

KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "final", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "override", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "unsafe", "use", "where", "while", "yield", "box", "macro",
}


def snake(name):
    name = re.sub(r"[^A-Za-z0-9]+", "_", name).strip("_")
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    return name.lower()


def pascal(name):
    return "".join(part[:1].upper() + part[1:] for part in re.split(r"[^A-Za-z0-9]+", snake(name)) if part)


def ident(name):
    name = snake(name)
    if name in ("self", "super", "crate"):
        return name + "_"
    return "r#" + name if name in KEYWORDS else name


def singular(name):
    if name.endswith("ies"):
        return name[:-3] + "y"
    return name[:-1] if name.endswith("s") and not name.endswith("ss") else name


def model_name(schema_name):
    name = re.sub(r"(Resource|Data|Request)$", "", schema_name) or schema_name
    # A request body named like the resource it writes: `WebhookEndpointData`.
    if name != schema_name and not schema_name.endswith("Resource") and name + "Resource" in SCHEMAS:
        return name + "Input"
    return name


def doc(text, indent=""):
    """The first paragraph of a spec description, made safe for rustdoc."""
    if not text:
        return ""
    para = text.strip().split("\n\n")[0]
    para = para.replace("```", "`").replace("[", "\\[").replace("]", "\\]")
    para = re.sub(r"<(?!https?://)", "\\\\<", para)
    para = re.sub(r"(?<![`<(\w/])(https?://[^\s`)>,]+[^\s`)>,.])", r"<\1>", para)
    return "".join(f"{indent}/// {line.strip()}".rstrip() + "\n" for line in para.split("\n"))


def nullable(schema):
    kind = schema.get("type")
    if isinstance(kind, list) and "null" in kind:
        return True
    return any(option.get("type") == "null" for option in schema.get("anyOf", []))


def without_null(schema):
    if "anyOf" in schema:
        rest = [option for option in schema["anyOf"] if option.get("type") != "null"]
        if len(rest) == 1:
            merged = dict(rest[0])
            return merged
        return {}
    kind = schema.get("type")
    if isinstance(kind, list):
        rest = [k for k in kind if k != "null"]
        merged = dict(schema)
        merged["type"] = rest[0] if len(rest) == 1 else None
        if merged["type"] is None:
            return {}
        return merged
    return schema


class Gen:
    def __init__(self):
        self.structs = {}  # name -> dict(fields, modes, doc, schema_name)
        self.enums = {}  # name -> dict(values, doc)
        self.pending = []
        self.type_of_const = {}
        for name, schema in SCHEMAS.items():
            const = schema.get("properties", {}).get("type", {}).get("const")
            if const and "attributes" in schema.get("properties", {}):
                # Two schemas can share a JSON:API type; the plain one is what `included` carries.
                if const not in self.type_of_const or len(name) < len(self.type_of_const[const]):
                    self.type_of_const[const] = name

    # --- types -------------------------------------------------------------

    def ty(self, schema, ctx, mode):
        """The Rust type for a schema. `ctx` names a struct or enum made for it."""
        schema = without_null(schema)
        if "$ref" in schema:
            return self.named(schema["$ref"].split("/")[-1], mode)
        kind = schema.get("type")
        if kind == "string":
            if "enum" in schema and schema["enum"] != ["true"]:
                return self.enum(ctx, schema)
            return "String"
        if kind == "integer":
            return "i64"
        if kind == "number":
            return "f64"
        if kind == "boolean":
            return "bool"
        if kind == "array":
            return f"Vec<{self.ty(schema.get('items', {}), singular(ctx) if not ctx.endswith('Item') else ctx, mode)}>"
        if kind == "object":
            if schema.get("properties"):
                return self.struct(ctx, schema, mode)
            extra = schema.get("additionalProperties")
            if isinstance(extra, dict) and extra:
                return f"std::collections::BTreeMap<String, {self.ty(extra, ctx + 'Value', mode)}>"
            return "serde_json::Map<String, serde_json::Value>"
        return "serde_json::Value"

    def named(self, schema_name, mode):
        schema = SCHEMAS[schema_name]
        name = model_name(schema_name)
        if "enum" in schema:
            return self.enum(name, schema)
        return self.struct(name, schema, mode, schema_name)

    def enum(self, name, schema):
        values = [v for v in schema["enum"] if v is not None]
        known = self.enums.get(name)
        if known and known["values"] != values:
            raise SystemExit(f"two enums want the name {name}")
        self.enums[name] = {"values": values, "doc": schema.get("description", "")}
        return name

    def struct(self, name, schema, mode, schema_name=None, extra_meta=None):
        known = self.structs.get(name)
        if known:
            if known["schema"] is not schema and json.dumps(known["schema"], sort_keys=True) != json.dumps(
                schema, sort_keys=True
            ):
                raise SystemExit(f"two structs want the name {name}")
            if mode not in known["modes"]:
                known["modes"].add(mode)
                self.pending.append(name)
            return name
        self.structs[name] = {
            "schema": schema, "modes": {mode}, "schema_name": schema_name, "fields": None,
            "doc": schema.get("description", ""), "meta": extra_meta or {},
        }
        self.pending.append(name)
        return name

    def field_type(self, owner, key, schema, mode):
        if (owner, key) in SECRET_FIELDS or (SECRET.search(key) and without_null(schema).get("type") == "string"):
            return "crate::Secret"
        if (owner, key) in FIELD_TYPES:
            return FIELD_TYPES[(owner, key)]
        if (key == "url" and PRESIGNED_OWNERS.match(owner)) or (owner, key) in PRESIGNED_FIELDS:
            return "crate::PresignedUrl"
        if is_folder_id(key, schema):
            return "String"
        if without_null(schema).get("type") == "string" and SIGNATURE in json.dumps(schema.get("examples", [])):
            return "crate::PresignedUrl"
        return self.ty(schema, owner + pascal(key), mode)

    def resolve(self):
        """Works out the fields of every struct, and the structs those need."""
        while self.pending:
            name = self.pending.pop()
            entry = self.structs[name]
            if len(entry["modes"]) > 1:
                raise SystemExit(f"{name} is both read and written; the generator keeps one shape per struct")
            for mode in list(entry["modes"]):
                self.fields_of(name, entry, mode)

    def fields_of(self, name, entry, mode):
        schema = entry["schema"]
        fields = []
        props = schema.get("properties", {})
        is_resource = mode == "read" and "attributes" in props and "id" in props
        if is_resource:
            fields.append(dict(key="id", where="resource", type="String", required=True, doc="The id."))
            attributes = props["attributes"]
            fields += self.object_fields(name, attributes, mode, "attributes")
            taken = {f["key"] for f in fields}
            for rel, rel_schema in props.get("relationships", {}).get("properties", {}).items():
                data = rel_schema["properties"]["data"]
                many = data.get("type") == "array"
                target = (data["items"] if many else data)["properties"]["type"]["const"]
                target_name = self.named(self.type_of_const[target], "read")
                key = rel if rel not in taken else rel + "_related"
                fields.append(dict(
                    key=key, wire=rel, where="related_many" if many else "related_one",
                    type=f"Vec<{target_name}>" if many else f"Option<Box<{target_name}>>", required=True,
                    doc=rel_schema.get("description") or "Filled from the answer's `included` resources, when the API sends them.",
                ))
                taken.add(key)
            for key, meta_schema in entry["meta"].items():
                if key in taken:
                    continue
                override = META_TYPES.get((name, key))
                kind = override or self.ty(meta_schema, name + pascal(key), mode)
                fields.append(dict(
                    key=key, where="meta", type=f"Option<{kind}>", required=False,
                    doc=meta_schema.get("description") or "Sent in the answer's `meta` by some calls.",
                ))
        else:
            fields = self.object_fields(name, schema, mode, "object")
        entry["fields"] = fields

    def object_fields(self, owner, schema, mode, where):
        required = set(schema.get("required", []))
        fields = []
        for key, prop in schema.get("properties", {}).items():
            if where == "object" and key == "type" and "const" in prop:
                continue
            must = key in required
            kind = self.field_type(owner, key, prop, mode)
            null = nullable(prop)
            if mode == "read":
                rust = kind if must and not null else f"Option<{kind}>"
            else:
                rust = kind
                if null:
                    rust = f"Option<{rust}>"
                if not must:
                    rust = f"Option<{rust}>"
            fields.append(dict(key=key, where=where, type=rust, base=kind, required=must, null=null,
                               folder_id=is_folder_id(key, prop), doc=prop.get("description", "")))
        return fields

    # --- rendering ---------------------------------------------------------

    def render_models(self):
        self.written = []
        out = [HEADER, "use crate::wire::{self, Doc, FromWire, ToWire, WireError};\nuse serde_json::Value;\n"]
        for name in sorted(self.enums):
            out.append(self.render_enum(name))
        registry = []
        for name in sorted(self.structs):
            entry = self.structs[name]
            # What a call takes goes to params.rs, what it returns stays here.
            (self.written if "write" in entry["modes"] else out).append(self.render_struct(name, entry))
            if entry["schema_name"] and "read" in entry["modes"]:
                registry.append((entry["schema_name"], name, entry["fields"]))
        out.append("/// A model's schema, the wire names it reads, and its decoder, which gives the model's `Debug` text.\n#[cfg(test)]\n"
                   "pub(crate) type ModelRow = (&'static str, &'static [&'static str], fn(&Value) -> Result<String, WireError>);\n\n"
                   "/// Every model read from a component schema, with the wire names it reads.\n#[cfg(test)]\n"
                   "pub(crate) const MODELS: &[ModelRow] = &[\n")
        for schema_name, name, fields in registry:
            keys = ", ".join(json.dumps(wire_path(f)) for f in fields)
            show = 'format!("{model:?}")'
            out.append(f"    ({json.dumps(schema_name)}, &[{keys}], |v| {name}::from_wire(v, &Doc::none()).map(|model| {show})),\n")
        out.append("];\n")
        return "".join(out)

    def render_enum(self, name):
        entry = self.enums[name]
        variants = [(pascal(v) if pascal(v)[:1].isalpha() else "V" + pascal(v), v) for v in entry["values"]]
        lines = [doc(entry["doc"]) or f"/// One of the values the API names for `{snake(name)}`.\n"]
        lines.append("#[derive(Debug, Clone, PartialEq, Eq, Hash)]\n#[non_exhaustive]\n")
        lines.append(f"pub enum {name} {{\n")
        for variant, value in variants:
            lines.append(f"    /// `{value}`\n    {variant},\n")
        lines.append("    /// A value this version of the SDK does not know.\n    Unknown(String),\n}\n\n")
        lines.append(f"impl {name} {{\n    /// The value as the API writes it.\n    pub fn as_str(&self) -> &str {{\n        match self {{\n")
        for variant, value in variants:
            lines.append(f"            Self::{variant} => {json.dumps(value)},\n")
        lines.append("            Self::Unknown(value) => value,\n        }\n    }\n}\n\n")
        lines.append(f"impl std::fmt::Display for {name} {{\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        f.write_str(self.as_str())\n    }}\n}}\n\n")
        lines.append(f"impl FromWire for {name} {{\n    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {{\n        Ok(match wire::text(v)? {{\n")
        for variant, value in variants:
            lines.append(f"            {json.dumps(value)} => Self::{variant},\n")
        lines.append("            other => Self::Unknown(other.to_owned()),\n        })\n    }\n}\n\n")
        lines.append(f"impl ToWire for {name} {{\n    fn to_wire(&self) -> Value {{\n        Value::String(self.as_str().to_owned())\n    }}\n}}\n\n")
        return "".join(lines)

    def render_struct(self, name, entry):
        fields = entry["fields"]
        read, write = "read" in entry["modes"], "write" in entry["modes"]
        lines = [doc(entry["doc"]) or f"/// {' '.join(snake(name).split('_')).capitalize()}.\n"]
        lines.append("#[derive(Debug, Clone, PartialEq)]\n#[non_exhaustive]\n")
        lines.append(f"pub struct {name} {{\n")
        for f in fields:
            lines.append(doc(f["doc"], "    ") or f"    /// `{f['key']}`\n")
            lines.append(f"    pub {ident(f['key'])}: {f['type']},\n")
        lines.append("}\n\n")
        if read:
            lines.append(f"impl FromWire for {name} {{\n    fn from_wire(v: &Value, doc: &Doc<'_>) -> Result<Self, WireError> {{\n")
            wheres = {f["where"] for f in fields}
            lines.append("        let o = wire::object(v)?;\n")
            if "attributes" in wheres:
                lines.append("        let a = wire::attributes(o);\n")
            lines.append("        let _ = doc;\n        Ok(Self {\n")
            for f in fields:
                key, wire_key = ident(f["key"]), json.dumps(f.get("wire", f["key"]))
                if f["where"] == "related_many":
                    expr = f"wire::related_many(o, {wire_key}, doc)?"
                elif f["where"] == "related_one":
                    expr = f"wire::related_one(o, {wire_key}, doc)?"
                elif f["where"] == "meta":
                    expr = f"wire::meta(doc, {wire_key})?"
                else:
                    source = "a" if f["where"] == "attributes" else "o"
                    call = "req" if not f["type"].startswith("Option<") else "opt"
                    expr = f"wire::{call}({source}, {wire_key})?"
                lines.append(f"            {key}: {expr},\n")
            lines.append("        })\n    }\n}\n\n")
        if write:
            lines.append(self.render_params_impl(name, fields))
        return "".join(lines)

    def render_params_impl(self, name, fields):
        musts = [f for f in fields if f["required"]]
        lines = [f"impl {name} {{\n"]
        args = ", ".join(f"{ident(f['key'])}: {arg_type(f['type'])}" for f in musts)
        lines.append("    /// Starts from the fields the API requires; the methods below set the others.\n")
        if len(musts) > 6:
            lines.append("    #[allow(clippy::too_many_arguments)]\n")
        lines.append(f"    pub fn new({args}) -> Self {{\n        Self {{\n")
        for f in fields:
            key = ident(f["key"])
            value = arg_value(key, f["type"]) if f["required"] else "None"
            lines.append(f"            {key},\n" if value == key else f"            {key}: {value},\n")
        lines.append("        }\n    }\n")
        for f in fields:
            if f["required"]:
                continue
            inner = f["type"][len("Option<"):-1]
            key = ident(f["key"])
            note = " Pass `None` to send null." if f.get("null") else ""
            lines.append(f"\n    /// Sets `{f['key']}`.{note}\n    #[must_use]\n")
            lines.append(f"    pub fn {key}(mut self, value: {arg_type(inner)}) -> Self {{\n")
            lines.append(f"        self.{key} = Some({arg_value('value', inner)});\n        self\n    }}\n")
        lines.append("}\n\n")
        if not musts:
            lines.append(f"impl Default for {name} {{\n    fn default() -> Self {{\n        Self::new()\n    }}\n}}\n\n")
        lines.append(f"impl ToWire for {name} {{\n    fn to_wire(&self) -> Value {{\n        let mut o = serde_json::Map::new();\n")
        for f in fields:
            key, wire_key = ident(f["key"]), json.dumps(f["key"])
            # The API's rule for a Folder id in a body is a whole number.
            to_wire = "folder_id_to_wire" if f.get("folder_id") else "to_wire"
            if f["required"]:
                lines.append(f"        o.insert({wire_key}.to_owned(), self.{key}.{to_wire}());\n")
            else:
                lines.append(f"        if let Some(value) = &self.{key} {{\n            o.insert({wire_key}.to_owned(), value.{to_wire}());\n        }}\n")
        lines.append("        Value::Object(o)\n    }\n}\n\n")
        return "".join(lines)

    # --- operations --------------------------------------------------------

    def operations(self):
        ops = {}
        for path, item in SPEC["paths"].items():
            for http, op in item.items():
                if http in ("get", "post", "put", "patch", "delete"):
                    ops[op["operationId"]] = (http.upper(), path, op)
        return ops

    def success(self, op):
        """(kind, type, doc-meta schemas, has a dry run) from the 2xx answers."""
        kind, model, meta, dry = "empty", None, {}, False
        for status, answer in op["responses"].items():
            if not status.startswith("2"):
                continue
            # An answer with `anyOf` comes in several shapes; a `meta` key only
            # some of them carry is read as optional, as every `meta` key is.
            shapes = [shape for body in answer.get("content", {}).values()
                      for shape in body["schema"].get("anyOf", [body["schema"]])]
            for shape in shapes:
                props = shape.get("properties", {})
                meta_props = props.get("meta", {}).get("properties", {})
                if "dry_run" in meta_props:
                    dry = True
                    continue
                data = props.get("data", {})
                if "$ref" in data:
                    kind, model = "one", data["$ref"].split("/")[-1]
                    meta = {**meta, **meta_props}
                elif data.get("type") == "array" and "$ref" in data.get("items", {}):
                    model = data["items"]["$ref"].split("/")[-1]
                    kind = "pages" if "last_page" in meta_props else "cursor" if "next_cursor" in meta_props else "many"
                else:
                    raise SystemExit(f"{op['operationId']}: an answer shape the generator does not know")
        return kind, model, meta, dry

    def query_struct(self, name, params):
        fields = []
        for p in params:
            wire_name, schema = p["name"], p.get("schema", {})
            if wire_name in ("page", "cursor"):
                continue
            key = re.sub(r"^filter\[(.*)\]$", r"\1", wire_name)
            form = "plain"
            if key.endswith("[]"):
                key, form = key[:-2], "repeat"
                kind = "Vec<String>"
            elif "<key>" in key:
                key, form = key.split(".")[0], "keyed"
                kind = "std::collections::BTreeMap<String, String>"
            elif schema.get("enum") == ["true"]:
                kind, form = "bool", "flag"
            elif is_folder_id(key, schema):
                kind = "String"
            else:
                kind = self.ty(schema, name + pascal(key), "write")
            must = bool(p.get("required"))
            fields.append(dict(key=key, wire=wire_name, form=form, required=must, base=kind,
                               type=kind if must else f"Option<{kind}>", doc=p.get("description", "")))
        return fields

    def render_query(self, name, fields, summary):
        lines = [f"/// The filters of: {summary.rstrip('.')}.\n#[derive(Debug, Clone, PartialEq)]\n#[non_exhaustive]\npub struct {name} {{\n"]
        for f in fields:
            lines.append(doc(f["doc"], "    ") or f"    /// `{f['wire']}`\n")
            lines.append(f"    pub {ident(f['key'])}: {f['type']},\n")
        lines.append("}\n\n")
        lines.append(self.render_params_impl(name, fields).split("impl ToWire")[0])
        lines.append(f"impl {name} {{\n    pub(crate) fn to_query(&self) -> Vec<(String, String)> {{\n        let mut q = Vec::new();\n")
        for f in fields:
            key = ident(f["key"])
            value = "value" if not f["required"] else f"&self.{key}"
            if f["form"] == "repeat":
                push = f"for item in {value}.iter() {{ q.push(({json.dumps(f['wire'])}.to_owned(), item.clone())); }}"
            elif f["form"] == "keyed":
                prefix = f["wire"].split("<key>")[0]
                push = f"for (key, item) in {value}.iter() {{ q.push((format!(\"{prefix}{{key}}]\"), item.clone())); }}"
            elif f["form"] == "flag":
                push = f"if {'*value' if not f['required'] else 'self.' + key} {{ q.push(({json.dumps(f['wire'])}.to_owned(), \"true\".to_owned())); }}"
            else:
                # The API's boolean rule takes `1` and `0` in a query string, not `true` and `false`.
                call = "query_bool" if f["base"] == "bool" else "query_value"
                push = f"q.push(({json.dumps(f['wire'])}.to_owned(), wire::{call}({value})));"
            if f["required"]:
                lines.append(f"        {push}\n")
            else:
                lines.append(f"        if let Some(value) = &self.{key} {{\n            {push}\n        }}\n")
        lines.append("        q\n    }\n}\n\n")
        return "".join(lines)

    def render_resources(self):
        ops = self.operations()
        missing = sorted(set(ops) - {row["operation_id"] for row in NAMES})
        if missing:
            raise SystemExit(f"names.json has no row for: {', '.join(missing)}")
        resources = {}
        params_out = [HEADER, "#[allow(unused_imports)]\nuse super::models::*;\n#[allow(unused_imports)]\nuse crate::wire::{self, FolderIdToWire, ToWire};\nuse serde_json::Value;\n\n"]
        registry = []
        for row in sorted(NAMES, key=lambda r: (r["resource"], r["operation_id"])):
            op_id = row["operation_id"]
            http, path, op = ops[op_id]
            methods = resources.setdefault(row["resource"], [])
            registry.append((op_id, http, path.removeprefix("/v1"), f"{row['resource']}.{row['method']}", row["also"]))
            if op_id in DOC_MODELS:
                body = next(iter(op["responses"]["200"]["content"].values()))["schema"]
                schema = body["anyOf"][0] if "anyOf" in body else body
                if "anyOf" in body:
                    # Fields only the first shape has are read as optional.
                    schema = dict(schema, required=[k for k in schema["required"] if k in body["anyOf"][1]["required"]])
                self.struct(DOC_MODELS[op_id], schema, "read", schema_name=None)
            kind, model, meta, dry = self.success(op) if op_id not in DOC_MODELS else ("doc", DOC_MODELS[op_id], {}, False)
            if model and kind != "doc":
                schema = SCHEMAS[model]
                usable_meta = {k: v for k, v in meta.items() if op_id not in HAND or k != "cost"}
                name = model_name(model)
                if name in self.structs:
                    self.structs[name]["meta"].update(usable_meta)
                    self.pending.append(name)
                else:
                    self.struct(name, schema, "read", model, usable_meta)
            if op_id in HAND:
                continue
            methods.append(self.render_method(row, http, path.removeprefix("/v1"), op, kind, model, dry, params_out))
        out = [HEADER, "use crate::http::ApiRequest;\nuse crate::list::{self, ListStream};\nuse crate::wire::{enc, ToWire};\nuse crate::{Client, Error};\n#[allow(unused_imports)]\nuse super::models::*;\n#[allow(unused_imports)]\nuse super::params::*;\n\n"]
        out.append("impl Client {\n")
        for resource in sorted(resources):
            out.append(f"    /// The `{resource}` calls.\n    pub fn {snake(resource)}(&self) -> {pascal(resource)}<'_> {{\n        {pascal(resource)} {{ client: self }}\n    }}\n\n")
        out.append("}\n\n")
        for resource in sorted(resources):
            out.append(f"/// The `{resource}` calls, from [`Client::{snake(resource)}`].\n#[derive(Debug, Clone, Copy)]\npub struct {pascal(resource)}<'a> {{\n    pub(crate) client: &'a Client,\n}}\n\n")
            if resources[resource]:
                out.append(f"impl {pascal(resource)}<'_> {{\n" + "\n".join(resources[resource]) + "}\n\n")
        out.append("/// Every operation of the spec: its id, HTTP method, path, the `resource.method` that\n/// sends it, and the other methods that send it too.\n#[cfg(test)]\n"
                   "pub(crate) const OPERATIONS: &[(&str, &str, &str, &str, &[&str])] = &[\n")
        for op_id, http, path, method, also in registry:
            out.append(f"    ({json.dumps(op_id)}, {json.dumps(http)}, {json.dumps(path)}, {json.dumps(method)}, &{json.dumps(also)}),\n")
        out.append("];\n")
        return "".join(out), params_out

    def render_method(self, row, http, path, op, kind, model, dry, params_out):
        # `move` is a Rust keyword.
        method = {"move": "move_to"}.get(row["method"], snake(row["method"]))
        args, path_args = [], []
        for name in re.findall(r"\{(\w+)\}", path):
            arg = snake(name) if snake(name).endswith("_id") else snake(name) + "_id"
            args.append(f"{arg}: &str")
            path_args.append(f"enc({arg})")
        fmt = re.sub(r"\{\w+\}", "{}", path)
        path_expr = f"format!({json.dumps(fmt)}, {', '.join(path_args)})" if path_args else f"{json.dumps(fmt)}.to_owned()"
        steps = []
        query = [p for p in op.get("parameters", []) if p.get("in") == "query"]
        optional_query = None
        if query:
            name = pascal(row["resource"]) + (pascal(row["method"]) if row["method"] != "query" else "") + "Query"
            fields = self.query_struct(name, query)
            if fields and all(f["required"] for f in fields) and len(fields) <= 2:
                for f in fields:
                    args.append(f"{ident(f['key'])}: {'&str' if f['base'] == 'String' else '&' + f['base']}")
                    steps.append(f".query(vec![({json.dumps(f['wire'])}.to_owned(), {ident(f['key'])}.to_string())])")
            elif fields:
                params_out.append(self.render_query(name, fields, op.get("summary", row["method"])))
                args.append(f"query: &{name}")
                steps.append(".query(query.to_query())")
                optional_query = name if not any(f["required"] for f in fields) else None
        body = op.get("requestBody", {}).get("content", {}).get("application/json", {}).get("schema")
        if body:
            if "$ref" in body:
                kind_name = self.named(body["$ref"].split("/")[-1], "write")
            else:
                kind_name = self.struct(pascal(row["resource"]) + pascal(row["method"]), body, "write")
            args.append(f"body: &{kind_name}")
            steps.append(".json(body.to_wire())")
        result = model_name(model) if model else None
        returns = {"one": result, "doc": result, "many": f"Vec<{result}>", "empty": "()"}.get(kind)
        summary = doc(op.get("summary", ""), "    ") + ("    ///\n" + doc(op.get("description", ""), "    ") if op.get("description") else "")
        request = f"ApiRequest::new({json.dumps(http)}, {path_expr})" + "".join(steps)
        arg_list = "".join(", " + a for a in args)
        out = []

        def emit(name, arg_list, request, lead=""):
            if kind in ("pages", "cursor"):
                out.append(f"{summary}{lead}    pub fn {name}(&self{arg_list}) -> ListStream<{result}> {{\n        list::{kind}(self.client.clone(), {request})\n    }}\n")
            else:
                tail = {"one": ".one()", "doc": ".whole()", "many": ".many()", "empty": ".map(|_| ())"}[kind]
                call = f"self.client.send({request}).await?{tail}" if kind != "empty" else f"self.client.send({request}).await{tail}"
                out.append(f"{summary}{lead}    pub async fn {name}(&self{arg_list}) -> Result<{returns}, Error> {{\n        {call}\n    }}\n")

        if optional_query:
            plain_args = "".join(", " + a for a in args if not a.startswith("query:"))
            emit(method, plain_args, request.replace(".query(query.to_query())", ""))
            emit(method + "_with", arg_list, request, "    ///\n    /// Takes filters.\n")
        else:
            emit(method, arg_list, request)
        if row["operation_id"] in OWN_IDEMPOTENCY_KEY:
            lead = ("    ///\n    /// Sends your own idempotency key in place of a fresh one. A second call with the same key\n"
                    "    /// and the same body changes nothing more and gets the first call's answer.\n")
            emit(method + "_with_idempotency_key", arg_list + ", idempotency_key: &str",
                 request + ".idempotency_key(idempotency_key)", lead)
        if dry:
            out.append(f"    /// What `{method}` would cost, without doing it.\n    pub async fn preview_{method}(&self{arg_list}) -> Result<OperationCost, Error> {{\n        self.client.send({request}.dry_run()).await?.cost()\n    }}\n")
        return "\n".join(out)


def wire_path(field):
    prefix = {"related_many": "relationships.", "related_one": "relationships.", "meta": "meta."}.get(field["where"], "")
    return prefix + field.get("wire", field["key"])


def is_folder_id(key, schema):
    return key in FOLDER_IDS and without_null(schema).get("type") == "integer"


def arg_type(rust):
    return "impl Into<String>" if rust == "String" else rust


def arg_value(name, rust):
    return f"{name}.into()" if rust == "String" else name


HEADER = "// Written by scripts/generate.py from openapi/v1.json and names.json. Do not edit.\n\n"


def main():
    gen = Gen()
    gen.struct("OperationCost", SCHEMAS["OperationCost"], "read", "OperationCost")
    resources, params_out = gen.render_resources()
    gen.resolve()
    models = gen.render_models()
    files = {
        "src/generated/models.rs": models,
        "src/generated/params.rs": "".join(params_out + gen.written),
        "src/generated/resources.rs": resources,
    }
    check = "--check" in sys.argv
    stale = []
    for path, text in files.items():
        # The same settings `cargo fmt` uses, so the gate's format check passes on these files.
        command = ["rustfmt", "--edition", "2021", "--config-path", str(ROOT / "rustfmt.toml"), "--emit", "stdout"]
        text = subprocess.run(command, input=text, capture_output=True, text=True, check=True).stdout
        target = ROOT / path
        if check:
            if not target.exists() or target.read_text() != text:
                stale.append(path)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
    if stale:
        raise SystemExit("generate: out of date, run scripts/generate.py: " + ", ".join(stale))
    print(f"generate: {len(gen.structs)} structs, {len(gen.enums)} enums, {len(NAMES)} operations"
          + (" (in step)" if check else ""))


if __name__ == "__main__":
    main()
