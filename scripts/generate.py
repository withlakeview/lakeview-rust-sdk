#!/usr/bin/env python3
"""Writes src/generated/ from api.json.

    scripts/generate.py           # write the files
    scripts/generate.py --check   # exit 1 when a file on disk differs

api.json is the API spec as the hub repo, lakeview-sdks, read it: every schema
and operation, with what the spec means already worked out. This script only
chooses the Rust for it. Every model, params struct and plain operation method
is written here, so a new field or operation in the spec arrives by running
this again. No operation and no field is named in this script.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
API = json.loads((ROOT / "api.json").read_text())
SCHEMAS = {row["name"]: row for row in API["schemas"]}
# The schema that reads each JSON:API type: what a relationship of that type holds.
RESOURCE_SCHEMAS = {row["type"]: row["schema"] for row in API["resource_types"]}

KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "final", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "override", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "unsafe", "use", "where", "while", "yield", "box", "macro",
}

# The type of an array's items when api.json leaves them out.
ANY = {"kind": "any"}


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


class Gen:
    def __init__(self):
        self.structs = {}  # name -> dict(schema, modes, schema_name, fields, doc, meta)
        self.enums = {}  # name -> dict(values, doc)
        self.pending = []
        self.queries = {}  # name -> the operation whose filters it holds

    # --- types -------------------------------------------------------------

    def ty(self, kind, ctx, mode):
        """The Rust type for a type of api.json. `ctx` names a struct or enum made for it."""
        name = kind["kind"]
        if name == "ref":
            return self.named(kind["schema"], mode)
        if name == "string":
            if kind.get("format") == "binary":
                return "crate::FilePart"
            if "enum" in kind and kind["enum"] != ["true"]:
                return self.enum(ctx, kind)
            return "String"
        if name == "integer":
            return "i64"
        if name == "number":
            return "f64"
        if name == "boolean":
            return "bool"
        if name == "array":
            return f"Vec<{self.ty(kind.get('items', ANY), singular(ctx) if not ctx.endswith('Item') else ctx, mode)}>"
        if name == "object":
            return self.struct(ctx, kind, mode)
        if name == "map":
            if "values" in kind:
                return f"std::collections::BTreeMap<String, {self.ty(kind['values'], ctx + 'Value', mode)}>"
            return "serde_json::Map<String, serde_json::Value>"
        return "serde_json::Value"

    def named(self, schema_name, mode):
        schema = SCHEMAS[schema_name]
        name = model_name(schema_name)
        if schema["kind"] == "string":
            return self.enum(name, schema)
        return self.struct(name, schema, mode, schema_name)

    def enum(self, name, kind):
        known = self.enums.get(name)
        if known and known["values"] != kind["enum"]:
            raise SystemExit(f"two enums want the name {name}")
        self.enums[name] = {"values": kind["enum"], "doc": kind.get("description", "")}
        return name

    def struct(self, name, schema, mode, schema_name=None):
        known = self.structs.get(name)
        if known:
            if known["schema"] is not schema and known["schema"]["fields"] != schema["fields"]:
                raise SystemExit(f"two structs want the name {name}")
            if mode not in known["modes"]:
                known["modes"].add(mode)
                self.pending.append(name)
            return name
        self.structs[name] = {
            "schema": schema, "modes": {mode}, "schema_name": schema_name, "fields": None,
            "doc": schema.get("description", ""),
        }
        self.pending.append(name)
        return name

    def field_type(self, owner, field, mode):
        key = field["name"]
        if field["kind"] == "string" and field.get("secret"):
            return "crate::Secret"
        if field.get("presigned"):
            return "crate::PresignedUrl"
        return self.ty(field, owner + pascal(key), mode)

    def check_names(self):
        """Stops when two things would be printed under one name. The compiler would refuse
        some of these and quietly merge none, but its message would name the output, not the
        two parts of api.json that met."""
        for name in self.structs:
            if name in self.enums:
                raise SystemExit(f"a struct and an enum both want the name {name}")
        for name, op_id in self.queries.items():
            if name in self.structs or name in self.enums:
                raise SystemExit(f"the filters of {op_id} and a model both want the name {name}")
        for name, entry in self.structs.items():
            unique_fields(name, entry["fields"])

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
        if mode != "read" or "resource" not in schema:
            entry["fields"] = self.object_fields(name, schema, mode, "object")
            return
        fields = [dict(key="id", where="resource", type="String", required=True, doc="The id.")]
        attributes = next(field for field in schema["fields"] if field["name"] == "attributes")
        if attributes["kind"] == "ref":
            attributes = SCHEMAS[attributes["schema"]]
        fields += self.object_fields(name, attributes, mode, "attributes")
        taken = {f["key"] for f in fields}
        for rel in schema["resource"]["relationships"]:
            target = self.named(RESOURCE_SCHEMAS[rel["type"]], "read")
            key = rel["name"] if rel["name"] not in taken else rel["name"] + "_related"
            fields.append(dict(
                key=key, wire=rel["name"], where="related_many" if rel["many"] else "related_one",
                type=f"Vec<{target}>" if rel["many"] else f"Option<Box<{target}>>", required=True,
                doc=rel.get("description") or "Filled from the answer's `included` resources, when the API sends them.",
            ))
            taken.add(key)
        # The meta the resource carries itself. A key the answer's `meta` repeats (a Folder's
        # `videos_count`) is read from here, where a list has it too.
        own = next((field for field in schema["fields"] if field["name"] == "meta"), None)
        for field in own["fields"] if own else []:
            key = field["name"]
            if key in taken:
                raise SystemExit(f"{name}: the resource's meta key {key} is also an attribute or a relationship")
            kind = self.ty(field, name + pascal(key), mode)
            must = own["required"] and field["required"]
            fields.append(dict(
                key=key, where="own_meta", type=kind if must else f"Option<{kind}>", required=must,
                doc=field.get("description", ""),
            ))
            taken.add(key)
        entry["fields"] = fields

    def object_fields(self, owner, schema, mode, where):
        fields = []
        for field in schema["fields"]:
            key, must, null = field["name"], field["required"], field.get("nullable", False)
            if where == "object" and key == "type" and "const" in field:
                continue
            kind = self.field_type(owner, field, mode)
            if mode == "read":
                rust = kind if must and not null else f"Option<{kind}>"
            else:
                rust = kind
                if null:
                    rust = f"Option<{rust}>"
                if not must:
                    rust = f"Option<{rust}>"
            fields.append(dict(key=key, where=where, type=rust, base=kind, required=must, null=null,
                               doc=field.get("description", "")))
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
        lines.append(f"impl FromWire for {name} {{\n    fn empty() -> Result<Self, WireError> {{\n        Ok(Self::Unknown(String::new()))\n    }}\n\n    fn from_wire(v: &Value, _: &Doc<'_>) -> Result<Self, WireError> {{\n        Ok(match wire::text(v)? {{\n")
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
            if "own_meta" in wheres:
                lines.append("        let m = wire::own_meta(o);\n")
            lines.append("        let _ = doc;\n        Ok(Self {\n")
            for f in fields:
                key, wire_key = ident(f["key"]), json.dumps(f.get("wire", f["key"]))
                if f["where"] == "resource":
                    expr = "wire::resource_id(o)?"
                elif f["where"] == "related_many":
                    expr = f"wire::related_many(o, {wire_key}, doc)?"
                elif f["where"] == "related_one":
                    expr = f"wire::related_one(o, {wire_key}, doc)?"
                else:
                    source = {"attributes": "a", "own_meta": "m"}.get(f["where"], "o")
                    call = "req" if not f["type"].startswith("Option<") else "opt"
                    expr = f"wire::{call}({source}, {wire_key})?"
                lines.append(f"            {key}: {expr},\n")
            lines.append("        })\n    }\n}\n\n")
        if write and entry.get("form"):
            lines.append(self.render_params_impl(name, fields).split("impl ToWire")[0])
            lines.append(f"impl {name} {{\n    pub(crate) fn to_form(&self) -> crate::http::Form {{\n        let mut form = crate::http::Form::new();\n")
            for f in fields:
                key, wire_key = ident(f["key"]), json.dumps(f["key"])
                call = "file" if f["base"] == "crate::FilePart" else "text"
                if f["required"]:
                    lines.append(f"        form.{call}({wire_key}, &self.{key});\n")
                else:
                    lines.append(f"        if let Some(value) = &self.{key} {{\n            form.{call}({wire_key}, value);\n        }}\n")
            lines.append("        form\n    }\n}\n\n")
        elif write:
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
            if f["required"]:
                lines.append(f"        o.insert({wire_key}.to_owned(), self.{key}.to_wire());\n")
            else:
                lines.append(f"        if let Some(value) = &self.{key} {{\n            o.insert({wire_key}.to_owned(), value.to_wire());\n        }}\n")
        lines.append("        Value::Object(o)\n    }\n}\n\n")
        return "".join(lines)

    # --- operations --------------------------------------------------------

    def query_struct(self, name, params):
        fields = []
        for p in params:
            key = re.sub(r"^filter\[(.*)\]$", r"\1", p["name"])
            form = "plain"
            if key.endswith("[]"):
                key, form = key[:-2], "repeat"
                kind = "Vec<String>"
            elif "<key>" in key:
                key, form = key.split(".")[0], "keyed"
                kind = "std::collections::BTreeMap<String, String>"
            elif p.get("enum") == ["true"]:
                kind, form = "bool", "flag"
            elif p.get("comma_list"):
                kind, form = self.ty({**p, "description": ""}, name + pascal(key), "write"), "commas"
            else:
                # The description says what the filter does. It goes on the field, and an
                # enum made for the filter's words keeps the plain line every such enum has.
                kind = self.ty({**p, "description": ""}, name + pascal(key), "write")
            fields.append(dict(key=key, wire=p["name"], form=form, required=p["required"], base=kind,
                               type=kind if p["required"] else f"Option<{kind}>", doc=p.get("description", "")))
        return fields

    def render_query(self, name, fields, summary):
        unique_fields(name, fields)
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
            elif f["form"] == "commas":
                # An empty list is left out: `include=` with no value would name one empty word.
                push = f"if !{value}.is_empty() {{ q.push(({json.dumps(f['wire'])}.to_owned(), wire::query_list({value}))); }}"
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
        resources = {}
        method_names = {}  # resource -> method name -> the operation that has it
        params_out = [HEADER, "#[allow(unused_imports)]\nuse super::models::*;\n#[allow(unused_imports)]\nuse crate::wire::{self, ToWire};\nuse serde_json::Value;\n\n"]
        registry = []
        for op in sorted(API["operations"], key=lambda row: (row["resource"], row["operation_id"])):
            op_id = op["operation_id"]
            methods = resources.setdefault(op["resource"], [])
            taken = method_names.setdefault(op["resource"], {})
            registry.append((op_id, op["http_method"], op["path"], f"{op['resource']}.{op['method']}"))
            answer = op.get("answer", {})
            form = answer.get("form")
            # A model can have the name of a group of calls (`Search`), so it is named with its module.
            result = "models::" + self.named(answer["model"], "read") if answer else None
            methods.append(self.render_method(op, form, result, params_out, taken))
        out = [HEADER, "use crate::http::ApiRequest;\nuse crate::list::{self, ListStream};\nuse crate::wire::{enc, ToWire};\nuse crate::{Client, Error};\n#[allow(unused_imports)]\nuse super::models::{self, *};\n#[allow(unused_imports)]\nuse super::params::*;\n\n"]
        out.append("impl Client {\n")
        for resource in sorted(resources):
            out.append(f"    /// The `{resource}` calls.\n    pub fn {snake(resource)}(&self) -> {pascal(resource)}<'_> {{\n        {pascal(resource)} {{ client: self }}\n    }}\n\n")
        out.append("}\n\n")
        for resource in sorted(resources):
            out.append(f"/// The `{resource}` calls, from [`Client::{snake(resource)}`].\n#[derive(Debug, Clone, Copy)]\npub struct {pascal(resource)}<'a> {{\n    pub(crate) client: &'a Client,\n}}\n\n")
            if resources[resource]:
                out.append(f"impl {pascal(resource)}<'_> {{\n" + "\n".join(resources[resource]) + "}\n\n")
        out.append("/// Every operation of the spec: its id, HTTP method, path, and the `resource.method` that sends it.\n#[cfg(test)]\n"
                   "pub(crate) const OPERATIONS: &[(&str, &str, &str, &str)] = &[\n")
        for op_id, http, path, method in registry:
            out.append(f"    ({json.dumps(op_id)}, {json.dumps(http)}, {json.dumps(path)}, {json.dumps(method)}),\n")
        out.append("];\n")
        return "".join(out), params_out

    def render_method(self, op, form, result, params_out, taken):
        method = ident(op["method"])
        args, path_args = [], []
        for name in op["path_params"]:
            arg = snake(name) if snake(name).endswith("_id") else snake(name) + "_id"
            args.append(f"{arg}: &str")
            path_args.append(f"enc({arg})")
        fmt = re.sub(r"\{\w+\}", "{}", op["path"])
        path_expr = f"format!({json.dumps(fmt)}, {', '.join(path_args)})" if path_args else f"{json.dumps(fmt)}.to_owned()"
        steps = []
        optional_query = None
        name = pascal(op["resource"]) + pascal(op["method"])
        if not name.endswith("Query"):
            name += "Query"
        fields = self.query_struct(name, op["query"])
        if fields and all(f["required"] for f in fields) and len(fields) <= 2:
            for f in fields:
                args.append(f"{ident(f['key'])}: {'&str' if f['base'] == 'String' else '&' + f['base']}")
                steps.append(f".query(vec![({json.dumps(f['wire'])}.to_owned(), {ident(f['key'])}.to_string())])")
        elif fields:
            if name in self.queries:
                raise SystemExit(f"the filters of {self.queries[name]} and of {op['operation_id']} both want the name {name}")
            self.queries[name] = op["operation_id"]
            params_out.append(self.render_query(name, fields, op["summary"]))
            args.append(f"query: &{name}")
            steps.append(".query(query.to_query())")
            optional_query = name if not any(f["required"] for f in fields) else None
        body = op.get("body")
        if body and body["content_type"] == "application/json":
            args.append(f"body: &{self.ty(body, pascal(op['resource']) + pascal(op['method']), 'write')}")
            steps.append(".json(body.to_wire())")
        elif body:
            form_body = self.ty(body, pascal(op["resource"]) + pascal(op["method"]), "write")
            self.structs[form_body]["form"] = True
            args.append(f"body: &{form_body}")
            steps.append(".multipart(body.to_form())")
        returns = {"one": result, "list": f"Vec<{result}>", None: "()"}.get(form)
        summary = doc(op["summary"], "    ") + ("    ///\n" + doc(op["description"], "    ") if op["description"] else "")
        request = f"ApiRequest::new({json.dumps(op['http_method'])}, {path_expr})" + "".join(steps)
        arg_list = "".join(", " + a for a in args)
        out = []

        def claim(name):
            if name in taken:
                raise SystemExit(f"{taken[name]} and {op['operation_id']} both want the method {op['resource']}.{name}")
            taken[name] = op["operation_id"]

        def emit(name, arg_list, request, lead=""):
            claim(name)
            if form in ("pages", "cursor"):
                out.append(f"{summary}{lead}    pub fn {name}(&self{arg_list}) -> ListStream<{result}> {{\n        list::{form}(self.client.clone(), {request})\n    }}\n")
            else:
                tail = {"one": ".one()", "list": ".many()", None: ".map(|_| ())"}[form]
                call = f"self.client.send({request}).await?{tail}" if form else f"self.client.send({request}).await{tail}"
                out.append(f"{summary}{lead}    pub async fn {name}(&self{arg_list}) -> Result<{returns}, Error> {{\n        {call}\n    }}\n")

        if optional_query:
            plain_args = "".join(", " + a for a in args if not a.startswith("query:"))
            plain_request = request.replace(".query(query.to_query())", "")
            emit(method, plain_args, plain_request)
            emit(method + "_with", arg_list, request, "    ///\n    /// Takes filters.\n")
            # A dry run answers with a cost and no record, so filters that are all optional have nothing to say to it.
            arg_list, request = plain_args, plain_request
        else:
            emit(method, arg_list, request)
        if op["dry_run"]:
            cost = "models::" + self.named(op["dry_run_answer"]["model"], "read")
            dry_run = snake(op["method"]) + "_dry_run"
            claim(dry_run)
            out.append(f"    /// What `{method}` would cost, without doing it.\n    pub async fn {dry_run}(&self{arg_list}) -> Result<{cost}, Error> {{\n        self.client.send({request}.dry_run()).await?.one()\n    }}\n")
        return "\n".join(out)


def unique_fields(owner, fields):
    """Stops when two fields of one struct would be printed under one name: a filter
    `filter[x]` beside a parameter `x`, or two wire names that differ only in their casing."""
    seen = {}
    for field in fields:
        name, wire = ident(field["key"]), field.get("wire", field["key"])
        if name in seen:
            raise SystemExit(f"{owner}: `{seen[name]}` and `{wire}` both want the field {name}")
        seen[name] = wire


def render_error_kinds():
    """The kind of an API error: one variant for each code of the spec's `ApiError`."""
    entry = next(f for f in SCHEMAS["ApiError"]["fields"] if f["name"] == "errors")["items"]
    codes = next(f for f in entry["fields"] if f["name"] == "code")["enum"]
    variants = {}
    for code in codes:
        variant = pascal(code)
        if variant in variants or variant == "Unknown":
            raise SystemExit(f"the error codes {variants.get(variant, 'unknown')} and {code} both want the kind {variant}")
        variants[variant] = code
    lines = [HEADER, "/// The error codes of the API.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n#[non_exhaustive]\npub enum ApiErrorKind {\n"]
    for variant, code in variants.items():
        lines.append(f"    /// `{code}`\n    {variant},\n")
    lines.append("    /// A code this version of the SDK does not know, no code, or an answer\n    /// that is not an error document.\n    Unknown,\n}\n\n")
    lines.append("impl ApiErrorKind {\n    /// Every code of the spec with its kind.\n    pub(crate) const ALL: &'static [(&'static str, ApiErrorKind)] = &[\n")
    for variant, code in variants.items():
        lines.append(f"        ({json.dumps(code)}, ApiErrorKind::{variant}),\n")
    lines.append("    ];\n\n    /// The code as the API writes it; `unknown` for [`ApiErrorKind::Unknown`].\n    pub fn as_str(&self) -> &'static str {\n        match self {\n")
    for variant, code in variants.items():
        lines.append(f"            Self::{variant} => {json.dumps(code)},\n")
    lines.append("            Self::Unknown => \"unknown\",\n        }\n    }\n}\n")
    return "".join(lines)


def wire_path(field):
    prefix = {"related_many": "relationships.", "related_one": "relationships.", "own_meta": "meta."}.get(field["where"], "")
    return prefix + field.get("wire", field["key"])


def arg_type(rust):
    return "impl Into<String>" if rust == "String" else rust


def arg_value(name, rust):
    return f"{name}.into()" if rust == "String" else name


# Names the file the code is written from: it is what a reader changes upstream.
HEADER = "// Written by scripts/generate.py from api.json. Do not edit.\n\n"


def main():
    gen = Gen()
    resources, params_out = gen.render_resources()
    gen.resolve()
    gen.check_names()
    models = gen.render_models()
    files = {
        "src/generated/errors.rs": render_error_kinds(),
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
    print(f"generate: {len(gen.structs)} structs, {len(gen.enums)} enums, {len(API['operations'])} operations"
          + (" (in step)" if check else ""))


if __name__ == "__main__":
    main()
