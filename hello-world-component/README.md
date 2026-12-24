# hello-world-component

`cargo-component` を使わず、標準の Cargo と `wasm32-wasip1` / `wasm32-wasip2` / `wasm32-wasip3` ターゲットで Hello, world! をビルドするサンプルです。

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wasm-tools 1.258.0`
- `wasmtime 29.0.1`

## コマンド

```zsh
cargo build --target wasm32-wasip1
wasmtime target/wasm32-wasip1/debug/hello-wasi-cli.wasm

cargo build --target wasm32-wasip2
wasmtime target/wasm32-wasip2/debug/hello-wasi-cli.wasm
wasm-tools component wit target/wasm32-wasip2/debug/hello-wasi-cli.wasm

cargo build --target wasm32-wasip3
wasm-tools component wit target/wasm32-wasip3/debug/hello-wasi-cli.wasm
```

`wasm32-wasip3` でビルドしたコンポーネントの実行には、WASI 0.3.0 に対応した新しい Wasmtime が必要です。
