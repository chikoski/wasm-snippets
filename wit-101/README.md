# wit-101

WIT introductory component built with `wit-bindgen 0.64.1` and `wasm32-wasip2` (no `cargo-component`).

## Verify

```sh
wasm-tools component wit wit
cargo build --target wasm32-wasip2
wasm-tools component wit target/wasm32-wasip2/debug/wit_101_hello_world.wasm
```
