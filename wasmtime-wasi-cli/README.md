# wasmtime-wasi-cli

Sample workspace for executing a `wasi:cli/command` component built with `wasm32-wasip2` from a Rust host using `wasmtime 51.0.x` and `wasmtime-wasi 51.0.x` (`p2` module, verified with `51.0.2`).

## Verify

```sh
cargo build -p hello-wasi-cli --target wasm32-wasip2
cargo run -p wasi-cli-host -- target/wasm32-wasip2/debug/hello-wasi-cli.wasm
cargo test -p wasi-cli-host
```
