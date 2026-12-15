#!/usr/bin/env python3
"""Checks the generator's choice of type for a field that holds a credential.

    scripts/test_generate.py

A field api.json marks `secret: true` becomes `crate::Secret`, whose `Debug` prints
`Secret(..)`, whatever the field is called. The crate's tests check that output.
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
