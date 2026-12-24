# wit-bindgen-ownership

`wit-bindgen` 0.64.1 の `ownership` オプションの挙動を、4つのクレートで比較するサンプルです。

- `pattern-owning`: `ownership: Owning` で常に所有型を生成する例
- `pattern1-result`: `Borrowing { duplicate_if_necessary: true }` で戻り値のみに使う型が所有型 `ScanLine` になる例
- `pattern2-param`: `Borrowing { duplicate_if_necessary: true }` で引数のみに使う型が借用型 `ScanLine<'a>` になる例
- `pattern3-both`: `Borrowing { duplicate_if_necessary: true }` で引数と戻り値の両方に使う型が `ScanLineParam<'a>` と `ScanLineResult` に複製される例

## 検証環境

- `rustc 1.100.1`
- `cargo 1.100.1`
- `wit-bindgen 0.64.1`
- `wasm-tools 1.258.0`

## コマンド

```zsh
cargo build --target wasm32-wasip2
wasm-tools validate target/wasm32-wasip2/debug/pattern_owning.wasm
wasm-tools validate target/wasm32-wasip2/debug/pattern1_result.wasm
wasm-tools validate target/wasm32-wasip2/debug/pattern2_param.wasm
wasm-tools validate target/wasm32-wasip2/debug/pattern3_both.wasm
```

`WIT_BINDGEN_DEBUG=<ディレクトリ>` を指定してビルドすると、マクロが生成した Rust コードをファイルへ出力して確認できます。
