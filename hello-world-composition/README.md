# hello-world-composition

`name-impl` と `hello-wasi-cli` の2つの Wasm コンポーネントを `wac` で合成するサンプルです。

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wit-bindgen 0.64.1`
- `wac-cli 0.12.1`
- `wasm-tools 1.258.0`

## ビルドと合成

```zsh
cargo build --release --target wasm32-wasip2

# wac plug による合成
wac plug \
  target/wasm32-wasip2/release/hello-wasi-cli.wasm \
  --plug target/wasm32-wasip2/release/name_impl.wasm \
  -o target/wasm32-wasip2/release/composed.wasm

wasm-tools validate target/wasm32-wasip2/release/composed.wasm
wasm-tools component wit target/wasm32-wasip2/release/composed.wasm

# wac compose による合成
wac compose compose.wac \
  --dep example:name-impl=target/wasm32-wasip2/release/name_impl.wasm \
  --dep example:hello-wasi-cli=target/wasm32-wasip2/release/hello-wasi-cli.wasm \
  -o target/wasm32-wasip2/release/composed-wac.wasm
```

`target/wasm32-wasip2/release/composed.wasm` を実行するには、WASI 0.2.12 に対応した Wasmtime が必要です。
