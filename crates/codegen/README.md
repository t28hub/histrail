# `histrail-codegen`

Writes the JSON Schema and TypeScript of [`histrail-protocol`](../protocol) into [`@histrail/protocol`](../../packages/protocol).

## Usage

Run these commands from the repository root:

```sh
# Write the generated files
just gen

# Fail if the generated files are out of date
just gen-check
```

## Output

| Path in `packages/protocol` | Content |
|---|---|
| `schemas/protocol.json` | The JSON Schema of every message, from schemars |
| `src/methods.ts` | `Methods`, which maps each method name to its params and result |
| `src/constants.ts` | `PROTOCOL_VERSION` |
| `src/index.ts` | Re-exports every other file |
| Other files in `src/` | The types of each module in `histrail-protocol`, such as `jsonrpc.ts`, from ts-rs |
