# hello-world-wit-package

WIT パッケージ `example:name@0.1.0` を定義し、`wit-bindgen` 0.64.1 と `wasm32-wasip2` で実装コンポーネントをビルドするサンプルです。

## 構成

- `interfaces/name/world.wit`: 公開用の WIT パッケージ定義
- `crates/name-impl`: `example:name/name-provider@0.1.0` を実装するライブラリークレート

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wit-bindgen 0.64.1`
- `wasm-tools 1.258.0`

## コマンド

```zsh
# WIT パッケージの検証
wasm-tools component wit interfaces/name

# コンポーネントのビルド
cargo build --manifest-path crates/name-impl/Cargo.toml --release --target wasm32-wasip2
wasm-tools validate crates/name-impl/target/wasm32-wasip2/release/name_impl.wasm
wasm-tools component wit crates/name-impl/target/wasm32-wasip2/release/name_impl.wasm
```

OCI レジストリーへの公開手順には `wkg wit build` と `wkg oci push` を使用します。
