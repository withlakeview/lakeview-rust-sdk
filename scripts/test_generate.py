#!/usr/bin/env python3
"""Checks two choices of the generator that the crate's tests cannot see.

    scripts/test_generate.py

A field api.json marks `secret: true` becomes `crate::Secret`, whose `Debug` prints
`Secret(..)`, whatever the field is called. The crate's tests check that output.

Two things that would be printed under one name stop the generator with a message
that names both. api.json has no such pair, so only this script shows it.
"""
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("generate", Path(__file__).with_name("generate.py"))
generate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generate)


def field_type(field):
    return generate.Gen().field_type("TestAccount", field, "read")


# A ready command with the API token in it: nothing in the name says credential.
marked = {"name": "claude_mcp_add", "required": True, "kind": "string", "secret": True}
plain = {"name": "mcp_url", "required": True, "kind": "string"}
# Only a string is a credential. A mark on anything else changes nothing.
number = {"name": "claude_mcp_add", "required": True, "kind": "integer", "secret": True}

assert field_type(marked) == "crate::Secret", field_type(marked)
assert field_type(plain) == "String", field_type(plain)
assert field_type(number) != "crate::Secret", field_type(number)
print("test_generate: a field marked secret is a crate::Secret")


def stops(call):
    try:
        call()
    except SystemExit as stop:
        return str(stop)
    return None


text = {"required": False, "kind": "string"}
# A filter and a plain parameter of one name would both be the field `state`.
shared = generate.Gen().query_struct("VideosListQuery", [{"name": "state", **text}, {"name": "filter[state]", **text}])
message = stops(lambda: generate.unique_fields("VideosListQuery", shared))
assert message and "filter[state]" in message and "`state`" in message, message
apart = generate.Gen().query_struct("VideosListQuery", [{"name": "state", **text}, {"name": "filter[status]", **text}])
assert stops(lambda: generate.unique_fields("VideosListQuery", apart)) is None

# A model and the filters of a call under one name.
gen = generate.Gen()
gen.struct("VideosListQuery", {"fields": []}, "read")
gen.queries["VideosListQuery"] = "v1.videos.index"
message = stops(gen.check_names)
assert message and "VideosListQuery" in message and "v1.videos.index" in message, message

# Two operations of one resource under one method name: a dry run beside a call named like it.
taken = {"reprocess_dry_run": "v1.videos.other"}
dry = next(op for op in generate.API["operations"] if op["dry_run"] and op["method"] == "reprocess")
message = stops(lambda: generate.Gen().render_method(dry, "one", "models::Operation", [], taken))
assert message and "v1.videos.other" in message and "reprocess_dry_run" in message, message

# A struct and an enum under one name.
gen = generate.Gen()
gen.struct("Verdict", {"fields": []}, "read")
gen.enum("Verdict", {"enum": ["allowed", "denied"]})
message = stops(gen.check_names)
assert message and "a struct and an enum" in message and "Verdict" in message, message

# The filters of two calls under one name.
listed = next(op for op in generate.API["operations"] if op["operation_id"] == "v1.videos.index")
gen = generate.Gen()
gen.render_method(listed, "pages", "models::Video", [], {})
message = stops(lambda: gen.render_method({**listed, "operation_id": "v1.videos.other"}, "pages", "models::Video", [], {}))
assert message and "v1.videos.index" in message and "v1.videos.other" in message and "VideosListQuery" in message, message


def kinds_of(codes):
    """What the generator says to an `ApiError` with these codes."""
    code = {"name": "code", "enum": codes}
    schema = {"fields": [{"name": "errors", "items": {"fields": [code]}}]}
    kept = generate.SCHEMAS["ApiError"]
    generate.SCHEMAS["ApiError"] = schema
    try:
        return stops(generate.render_error_kinds)
    finally:
        generate.SCHEMAS["ApiError"] = kept


# Two error codes under one kind, and a code that would be the kind for no known code.
message = kinds_of(["rate_limited", "rate-limited"])
assert message and "rate_limited" in message and "rate-limited" in message, message
message = kinds_of(["unknown"])
assert message and "Unknown" in message, message
assert kinds_of(["rate_limited", "conflict"]) is None
print("test_generate: two things under one name stop the generator")
