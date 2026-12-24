# wasmtime-cli-tips

Small Wasm core module and WASI component samples for testing `wasmtime` CLI options (`--invoke`, `--env`, `--dir`).

Verified locally with `wasmtime 29.0.1` and `rustc 1.100.1`. See the article for notes on differences from `wasmtime 51.x`.

## Verify

```sh
cargo build -p hello-lib --target wasm32-wasip1 --release
cargo build -p env-hello --target wasm32-wasip2 --release

wasmtime --invoke four target/wasm32-wasip1/release/hello_lib.wasm
wasmtime --invoke add target/wasm32-wasip1/release/hello_lib.wasm 3 4

# Note: with rustc 1.100.1 + local wasmtime 29.0.1, wasm32-wasip2 binaries
# require -S cli-exit-with-code=y (wasi:cli/exit@0.2.12).
name=chikoski wasmtime -S cli-exit-with-code=y target/wasm32-wasip2/release/env-hello.wasm
name=chikoski wasmtime -S cli-exit-with-code=y --env name target/wasm32-wasip2/release/env-hello.wasm
wasmtime -S cli-exit-with-code=y --env name=wasm target/wasm32-wasip2/release/env-hello.wasm
wasmtime -S cli-exit-with-code=y --dir=sample-data::/data --env DATA_FILE=/data/greeting.txt target/wasm32-wasip2/release/env-hello.wasm

# The same commands work on wasm32-wasip1 without -S cli-exit-with-code=y:
cargo build -p env-hello --target wasm32-wasip1 --release
wasmtime --dir=sample-data::/data --env DATA_FILE=/data/greeting.txt target/wasm32-wasip1/release/env-hello.wasm
```
