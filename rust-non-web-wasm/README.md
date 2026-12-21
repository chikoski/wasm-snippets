# rust-non-web-wasm

Zenn 記事「Rust での非 Web 向け Wasm モジュール作成」向けのサンプルです。

Rust 2024 Edition の `#[link(wasm_import_module = "env")]`、`unsafe extern "C"`、`#[unsafe(no_mangle)]`、`#[unsafe(export_name = "...")]` を使用しています。

## ビルド方法

`wasm32-unknown-unknown` と `wasm32-wasip1` ではそのままビルドできます。

```sh
cargo build --release --target wasm32-unknown-unknown
cargo build --release --target wasm32-wasip1
```

## 検証方法

```sh
wasm-tools validate target/wasm32-unknown-unknown/release/rust_non_web_wasm.wasm
wasm-tools validate target/wasm32-wasip1/release/rust_non_web_wasm.wasm
wasm-tools print target/wasm32-unknown-unknown/release/rust_non_web_wasm.wasm
```

`rustc 1.100.1` と `wasm-tools 1.258.0` で検証し、エクスポート関数 `add`、`add_e`、`my-add` とインポート関数 `env::rand` が含まれることを確認しました。`wasm32-wasip1` ではランタイム初期化用の `_initialize` もエクスポートされます。

## `wasm32-wasip2` に関する注記

このクレートは生の `env::rand` インポートを含むため、`cargo build --release --target wasm32-wasip2` は `wasm-component-ld` によるコンポーネント化でエラーになります。コンポーネントモデルを扱う `wasm32-wasip2` では、WIT と `wit-bindgen` を使って型付きのインターフェースを定義します。
