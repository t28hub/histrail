# `@histrail/protocol`

TypeScript types and constants generated from [`histrail-protocol`](../../crates/protocol), so change that crate and run `just gen` instead of editing this package.

## Installation

Add the package to `dependencies`:

```sh
pnpm -C <package-dir> add --workspace @histrail/protocol
```

## Usage

Build a request with the protocol version and the params its method takes:

```ts
import { type Methods, PROTOCOL_VERSION, type Params, type Request } from '@histrail/protocol';

const request: Request<Params<Methods['pages/ingest']['params']>> = {
  jsonrpc: '2.0',
  id: 1,
  method: 'pages/ingest',
  params: {
    _meta: { protocolVersion: PROTOCOL_VERSION },
    url: 'https://example.com/',
    title: 'Example',
    canonicalUrl: null,
    lang: 'en',
    text: 'Hello, world!',
  },
};
```
