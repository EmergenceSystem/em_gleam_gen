# em_gleam_gen

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Emergence agent — generates Gleam source code from an [AlephTree](https://github.com/aleph-lang/aleph-syntax-tree) intermediate representation.

This agent is the Emergence network integration of the [`gleamgen`](https://crates.io/crates/gleamgen) aleph-lang crate.

---

## Role in the Aleph pipeline

```
Source code (any language)
      ↓  em_*_parser
  AlephTree (JSON)
      ↓  em_betareduction / em_constant_folding  (optional)
  AlephTree (JSON)
      ↓  em_gleam_gen  (this agent)
   Gleam source code
```

---

## Query protocol

**Input** (`body`): JSON-serialized `aleph_tree` embryo

**Output**: JSON array containing one `code` embryo:
```json
[{
  "type": "code",
  "properties": {
    "language": "gleam",
    "source_language": "python",
    "content": "// generated gleam..."
  }
}]
```

---

## Capabilities

```rust
vec!["generator", "gleam"]
```

---

## Deployment

```bash
git clone https://github.com/EmergenceSystem/em_gleam_gen
cd em_gleam_gen
cargo build --release
./target/release/em_gleam_gen
```

Configure via environment variables:
- `EM_DISCO_NODES` — comma-separated `host:port` list (default: `localhost:8080`)
- `EM_FILTER_JWT` — optional JWT token
- `EM_FILTER_RECONNECT_MS` — reconnect delay in ms (default: 5000)
