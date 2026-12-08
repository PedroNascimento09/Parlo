# SPDX-License-Identifier: AGPL-3.0-only
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "docs" / "openapi.json"
OUTPUT = ROOT / "sdk" / "typescript" / "parlo.ts"
HEADER = "// Generated from docs/openapi.json by tools/openapi_sdk.py. Do not edit.\n"


def named(name):
    return "ApiError" if name == "Error" else name


def type_of(schema, spec):
    if not schema:
        return "unknown"
    ref = schema.get("$ref")
    if ref:
        return named(ref.rsplit("/", 1)[-1])
    if schema.get("type") == "null":
        return "null"
    kinds = schema.get("type")
    if isinstance(kinds, list):
        return " | ".join(type_of({**schema, "type": kind}, spec) for kind in kinds)
    if kinds == "array":
        item = type_of(schema.get("items", {}), spec)
        return f"({item})[]" if "|" in item else f"{item}[]"
    if kinds == "object":
        properties = schema.get("properties")
        if not properties:
            return "Record<string, unknown>"
        required = set(schema.get("required", []))
        fields = []
        for name, value in properties.items():
            mark = "" if name in required else "?"
            fields.append(f"{name}{mark}: {type_of(value, spec)};")
        return "{ " + " ".join(fields) + " }"
    if kinds == "integer" or kinds == "number":
        return "number"
    if kinds == "boolean":
        return "boolean"
    if kinds == "string":
        if schema.get("format") == "binary":
            return "Blob"
        values = schema.get("enum")
        if values:
            return " | ".join(json.dumps(value) for value in values)
        return "string"
    return "unknown"


def schema_block(name, schema, spec):
    if schema.get("type") == "object" and schema.get("properties"):
        required = set(schema.get("required", []))
        lines = [f"export interface {name} {{"]
        for field, value in schema["properties"].items():
            mark = "" if field in required else "?"
            lines.append(f"  {field}{mark}: {type_of(value, spec)};")
        lines.append("}")
        return "\n".join(lines)
    return f"export type {name} = {type_of(schema, spec)};"


def camel(name):
    head, *tail = name.split("_")
    return head + "".join(part.capitalize() for part in tail)


def response_type(operation, spec):
    response = operation.get("responses", {}).get("200", {})
    content = response.get("content", {})
    if not content:
        return "void"
    if "application/json" in content:
        return type_of(content["application/json"].get("schema", {}), spec)
    for kind in content:
        if kind.startswith("text/"):
            return "string"
        if kind.startswith("audio/") or kind == "application/octet-stream":
            return "Blob"
    return "unknown"


def parameters(operation):
    path = []
    query = []
    for parameter in operation.get("parameters", []):
        if parameter.get("in") == "path":
            path.append((parameter["name"], camel(parameter["name"])))
        elif parameter.get("in") == "query":
            query.append((parameter["name"], parameter))
    return path, query


def body_type(operation, spec):
    body = operation.get("requestBody", {}).get("content", {})
    if "application/json" in body:
        return type_of(body["application/json"].get("schema", {}), spec)
    if "multipart/form-data" in body:
        return "FormData"
    return None


def method(operation, verb, path, spec):
    name = operation.get("operationId")
    if not name:
        raise SystemExit(f"{verb.upper()} {path} has no operationId")
    path_parameters, query_parameters = parameters(operation)
    arguments = [f"{typed}: string" for _, typed in path_parameters]
    payload = body_type(operation, spec)
    if payload:
        arguments.append(f"body: {payload}")
    if query_parameters:
        fields = []
        for field, parameter in query_parameters:
            mark = "" if parameter.get("required") else "?"
            fields.append(f"{field}{mark}: {type_of(parameter.get('schema', {}), spec)};")
        arguments.append("query" + ("" if all(p.get("required") for _, p in query_parameters) else "?") + ": { " + " ".join(fields) + " }")
    call_path = path
    for raw, typed in path_parameters:
        call_path = call_path.replace("{" + raw + "}", "${encodeURIComponent(" + typed + ")}")
    call = f'this.send("{verb.upper()}", `{call_path}`'
    if payload and query_parameters:
        call += ", query, body"
    elif payload:
        call += ", undefined, body"
    elif query_parameters:
        call += ", query"
    call += ")"
    return (
        f"  async {name}({', '.join(arguments)}): Promise<{response_type(operation, spec)}> {{\n"
        f"    return {call};\n"
        f"  }}\n"
    )


def render(spec):
    blocks = [HEADER]
    for name, schema in spec.get("components", {}).get("schemas", {}).items():
        blocks.append(schema_block(named(name), schema, spec) + "\n")
    blocks.append(
        "export interface ParloOptions {\n"
        "  baseUrl?: string;\n"
        "  token: string;\n"
        "  fetch?: typeof fetch;\n"
        "}\n"
    )
    blocks.append(
        "export class ParloError extends Error {\n"
        "  status: number;\n"
        "  constructor(status: number, message: string) {\n"
        "    super(message);\n"
        "    this.status = status;\n"
        "  }\n"
        "}\n"
    )
    methods = []
    for path, operations in spec.get("paths", {}).items():
        for verb, operation in operations.items():
            methods.append(method(operation, verb, path, spec) + "\n")
    blocks.append(
        "export class Parlo {\n"
        "  private baseUrl: string;\n"
        "  private token: string;\n"
        "  private doFetch: typeof fetch;\n"
        "  constructor(options: ParloOptions) {\n"
        "    this.baseUrl = (options.baseUrl || \"http://127.0.0.1:8787\").replace(/\\/+$/, \"\");\n"
        "    this.token = options.token;\n"
        "    this.doFetch = options.fetch || fetch;\n"
        "  }\n\n"
        "  private async send<T>(method: string, path: string, query?: Record<string, unknown>, body?: unknown): Promise<T> {\n"
        "    const url = new URL(this.baseUrl + path);\n"
        "    if (query) {\n"
        "      for (const [key, value] of Object.entries(query)) {\n"
        "        if (value !== undefined && value !== null && value !== \"\") url.searchParams.set(key, String(value));\n"
        "      }\n"
        "    }\n"
        "    const headers: Record<string, string> = { \"x-parlo-token\": this.token };\n"
        "    let payload: BodyInit | undefined;\n"
        "    if (body instanceof FormData) payload = body;\n"
        "    else if (body !== undefined) {\n"
        "      headers[\"content-type\"] = \"application/json\";\n"
        "      payload = JSON.stringify(body);\n"
        "    }\n"
        "    const response = await this.doFetch(url.toString(), { method, headers, body: payload as BodyInit });\n"
        "    if (!response.ok) {\n"
        "      let message = response.statusText || \"Parlo answered \" + response.status;\n"
        "      try {\n"
        "        const payload = await response.json();\n"
        "        const detail = payload && (payload.error || payload.detail);\n"
        "        if (detail && typeof detail === \"object\" && typeof detail.message === \"string\") message = detail.message;\n"
        "        else if (typeof detail === \"string\") message = detail;\n"
        "      } catch (ignored) {\n"
        "        void ignored;\n"
        "      }\n"
        "      throw new ParloError(response.status, message);\n"
        "    }\n"
        "    const type = response.headers.get(\"content-type\") || \"\";\n"
        "    if (type.includes(\"application/json\")) return (await response.json()) as T;\n"
        "    if (type.startsWith(\"text/\")) return (await response.text()) as T;\n"
        "    return (await response.blob()) as T;\n"
        "  }\n\n"
        + "".join(methods)
        + "}\n"
    )
    return "\n".join(blocks)


def main(argv):
    spec = json.loads(SPEC.read_text(encoding="utf-8"))
    rendered = render(spec)
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != rendered:
            print(f"{OUTPUT.relative_to(ROOT)} does not match docs/openapi.json; run tools/openapi_sdk.py")
            return 1
        print(f"{OUTPUT.relative_to(ROOT)} matches docs/openapi.json")
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(rendered, encoding="utf-8")
    print(f"wrote {OUTPUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
