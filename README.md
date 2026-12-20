<h1 align="center">
    <img src="./logo-flat.png" width="200px" height="200px" /><br>
    yxplog-server
</h1>

QSO logging system REST API server developed by JA1YXP, written in Rust with an OpenAPI-first architecture.

## OpenAPI Specification & Code Generation

The API contract is defined in [`openapi.yml`](./openapi.yml). The Axum server crate in [`crates/yxplog-openapi`](./crates/yxplog-openapi) is auto-generated from `openapi.yml` using `openapi-generator-cli`:

```bash
openapi-generator-cli validate -i openapi.yml
openapi-generator-cli generate -i openapi.yml -g rust-axum -o crates/yxplog-openapi \
  --additional-properties=packageName=yxplog_openapi,packageVersion=0.2.0
```

## Running the Server

```bash
cargo run -- --port 8080
```

## Testing

```bash
cargo test
```
