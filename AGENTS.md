# Agent Instructions

## OpenAPI-First Workflow

- [`openapi.yml`](./openapi.yml) is the source of truth for all HTTP endpoints and request/response schemas.
- Regenerate `crates/yxplog-openapi` with `openapi-generator-cli -g rust-axum` whenever `openapi.yml` changes; do not hand-edit generated files in `crates/yxplog-openapi`.
- Verify changes with `cargo test`.
