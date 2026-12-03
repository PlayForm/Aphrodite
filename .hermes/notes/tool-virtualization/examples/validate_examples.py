"""Small offline schema subset validator; no provider/network dependencies."""

import json
import re
from pathlib import Path


ROOT = Path(__file__).parent


def read(name):
    return json.loads((ROOT / name).read_text(encoding="utf-8"))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate(value, schema):
    if "anyOf" in schema:
        for option in schema["anyOf"]:
            try:
                validate(value, option)
                return
            except ValueError:
                continue
        raise ValueError("anyOf mismatch")
    kind = schema.get("type")
    types = {"object": dict, "array": list, "string": str,
             "boolean": bool, "integer": int}
    if kind in types:
        require(type(value) is types[kind], f"expected {kind}")
    if kind == "object":
        for key in schema.get("required", []):
            require(key in value, f"missing {key}")
        for key, child in value.items():
            properties = schema.get("properties", {})
            if key in properties:
                validate(child, properties[key])
            else:
                require(schema.get("additionalProperties", True), f"extra {key}")
    if kind == "array":
        for child in value:
            validate(child, schema["items"])
    if "enum" in schema:
        require(value in schema["enum"], "enum mismatch")
    if "pattern" in schema:
        require(re.fullmatch(schema["pattern"], value), "pattern mismatch")
    if "minimum" in schema:
        require(value >= schema["minimum"], "below minimum")
    if "maximum" in schema:
        require(value <= schema["maximum"], "above maximum")


def conditional(profile, name, args):
    if profile != "relational":
        return
    if name == "read":
        require(sum(k in args for k in ("path", "ref", "tool")) == 1,
                "read needs exactly one target")
        if "symbol" in args:
            require("path" in args or "ref" in args, "symbol requires file/ref")
    if name == "run":
        shell_fields = {"command", "workdir", "timeout", "background", "notify",
                        "pty", "heartbeat", "persist_on_release"}
        if args["kind"] == "shell":
            require("command" in args and "code" not in args and "reset" not in args,
                    "shell args")
        else:
            require("code" in args and not shell_fields.intersection(args), "python args")
    if name == "apply":
        required = {"write": {"path", "content"},
                    "replace": {"path", "old_string", "new_string"},
                    "patch": {"patch"}}[args["op"]]
        allowed = required | {"op", "view"}
        if args["op"] == "replace":
            allowed |= {"replace_all"}
        require(required <= args.keys() <= allowed, "mutation args")
    if name == "state":
        if args["domain"] == "process":
            require(args["action"] not in {"stats", "catalog"}, "process action")
            require(args["action"] == "list" or "session_id" in args, "process ID")
        else:
            require(args["action"] in {"stats", "catalog"}, "evidence action")


def main():
    profiles = read("schemas.json")
    calls = read("calls.json")
    observations = read("observations.json")
    def check(call):
        schema = next(x for x in profiles[call["profile"]] if x["name"] == call["tool"])
        validate(call["args"], schema["parameters"])
        conditional(call["profile"], call["tool"], call["args"])
    for call in calls["positive"]:
        check(call)
    for call in calls["negative"]:
        try:
            check(call)
        except ValueError:
            continue
        raise AssertionError(f"negative accepted: {call}")
    for case in observations["cases"]:
        schema = next((x for x in profiles["native_plus"] if x["name"] == case["tool"]), None)
        if schema:
            validate(case["args"], schema["parameters"])
        require(case["after"]["delivery"] in {"full", "project", "reference", "ack", "compress"},
                "unknown delivery")
        if case["after"].get("audience") in {"program", "unknown"}:
            require(case["after"]["delivery"] == "full", "audience must be full")
        if case["after"].get("store_available") is False:
            require(case["after"]["delivery"] != "reference", "reference without store")
    print(f"PASS: {len(calls['positive'])} positive, {len(calls['negative'])} negative, "
          f"{len(observations['cases'])} observations")


if __name__ == "__main__":
    main()
