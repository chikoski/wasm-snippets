# vscode-wit-sample

Zenn 記事「Visual Studio Code WIT IDL plugin」向けの WIT サンプルです。

現行の WIT 仕様に合わせて、浮動小数点型に `float32` ではなく `f32` を使用しています。

## ファイル構成

- `wit/world.wit`: 分数を表す `fraction` インターフェースと `fraction-component` ワールドの定義です。

## 検証方法

`cargo-component` は保守停止のため `RUSTSEC-2025-0174` に登録されています。WIT 定義の構文確認には `wasm-tools component wit` を利用します。

```sh
wasm-tools component wit wit
```

エラーが出力されず、解決済みの WIT 定義が表示されれば構文は有効です。
