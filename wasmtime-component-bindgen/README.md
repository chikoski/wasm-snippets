# wasmtime-component-bindgen

Sample workspace for running a WIT-defined WebAssembly component from a Rust host using `wasmtime 51.0.x` (verified with `51.0.2`) and `wit-bindgen 0.64.1`.

## Layout

- `wit/world.wit` - `example:grep` package with `filter` interface and `guest` world
- `guest/` - Rust `cdylib` component built for `wasm32-unknown-unknown` and wrapped with `wasm-tools component new` so the host needs only `wasmtime` (no WASI imports)
- `host/` - Rust host embedding `wasmtime::component::bindgen!`
- `sample.txt` - input file for running the host

## Verify

```sh
cargo build -p grep-guest --target wasm32-unknown-unknown --release
wasm-tools component new target/wasm32-unknown-unknown/release/grep_guest.wasm -o target/grep_guest.component.wasm
cargo run -p grep-host -- --component target/grep_guest.component.wasm --input sample.txt
```

To inspect generated bindings, pass `WASMTIME_DEBUG_BINDGEN=<dir>` when building `grep-host`.
