# wit-rust-resource

WIT `resource` example implemented with `wit-bindgen 0.64.1` and `RefCell`, transpiled with `jco`, and executed with Deno.

## Verify

```sh
wasm-tools component wit wit
cargo build --release --target wasm32-wasip2
wasm-tools component wit target/wasm32-wasip2/release/counter.wasm

cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/counter.wasm -o target/counter.component.wasm
jco transpile -o ./ts --no-nodejs-compat target/counter.component.wasm
deno run -A ./run-counter.ts
```

Note: generated `./ts/` output is not committed; regenerate it with `jco transpile`.
