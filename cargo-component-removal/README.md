# cargo-component-removal

`cargo-component` を使わず、`wit-bindgen` 0.64.1 と `cargo build --target wasm32-wasip2` だけで Wasm コンポーネントをビルドする最小構成のサンプルです。

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wit-bindgen 0.64.1`
- `wasm-tools 1.258.0`

## コマンド

```zsh
cargo build --target wasm32-wasip2
wasm-tools validate target/wasm32-wasip2/debug/hello_component.wasm
wasm-tools component wit target/wasm32-wasip2/debug/hello_component.wasm
```

`wit-bindgen` 0.64.1 ではランタイムサポートがクレートに同梱されるため、`wit-bindgen-rt` を別途追加する必要はありません。
