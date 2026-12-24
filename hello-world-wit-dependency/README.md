# hello-world-wit-dependency

他の WIT パッケージ `example:name@0.1.0` に依存する `example:hello-wasi@0.1.0` を定義し、CLI コンポーネントから利用するサンプルです。

## 構成

- `interfaces/name`: 依存先 WIT パッケージ
- `interfaces/hello-wasi`: `example:name/name-provider@0.1.0` をインポートする WIT パッケージと `wkg.toml`
- `crates/hello-wasi-cli`: `wit/deps/name/` に依存 WIT を配置して `wit-bindgen` 0.64.1 でビルドする CLI コンポーネント

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wit-bindgen 0.64.1`
- `wasm-tools 1.258.0`
- `wasmtime 29.0.1`

## コマンド

```zsh
cargo build --manifest-path crates/hello-wasi-cli/Cargo.toml --release --target wasm32-wasip2
wasm-tools validate crates/hello-wasi-cli/target/wasm32-wasip2/release/hello-wasi-cli.wasm
wasm-tools component wit crates/hello-wasi-cli/target/wasm32-wasip2/release/hello-wasi-cli.wasm
```

このコンポーネントは `example:name/name-provider@0.1.0` の実装を持たないため、単体では実行できません。
