# ruby-wasm-on-wasmtime

Zenn 記事「Ruby スクリプトを wasmtime 上で走らせるまで」向けのサンプルです。

## ファイル構成

- `lib/hello.rb`: WASI 環境で標準出力へ応答を書き出す最小の Ruby スクリプトです。

## 実行手順

[ruby/ruby.wasm の Releases](https://github.com/ruby/ruby.wasm/releases) から `ruby-4.0-wasm32-unknown-wasip1-full.tar.gz` を取得して展開します。Ruby 3.4 系列を使いたい場合は `ruby-3.4-wasm32-unknown-wasip1-full.tar.gz` を選択できます。

```sh
curl -LO https://github.com/ruby/ruby.wasm/releases/latest/download/ruby-4.0-wasm32-unknown-wasip1-full.tar.gz
tar zxf ruby-4.0-wasm32-unknown-wasip1-full.tar.gz
```

現行の Wasmtime では `--mapdir` オプションが廃止され、`--dir HOST_DIR::GUEST_DIR` 形式に統合されています。

```sh
wasmtime \
  --dir . \
  --dir ./ruby-4.0-wasm32-unknown-wasip1-full/usr::/usr \
  ruby-4.0-wasm32-unknown-wasip1-full/usr/local/bin/ruby \
  -- lib/hello.rb
```

単一の Wasm ファイルにまとめたい場合は `ruby_wasm` gem が提供する `rbwasm pack` を利用できます。

```sh
rbwasm pack ruby-4.0-wasm32-unknown-wasip1-full/usr/local/bin/ruby \
  --dir ./lib::/lib \
  --dir ./ruby-4.0-wasm32-unknown-wasip1-full/usr::/usr \
  -o hello-ruby.wasm
wasmtime hello-ruby.wasm /lib/hello.rb
```

## 検証環境に関する注記

このリポジトリーの作成環境で確認できた Wasmtime CLI は `29.0.1` です。記事中で参照している Wasmtime `51.0.1` の公式ドキュメントと `--dir HOST_DIR::GUEST_DIR` 形式は、`29.0.1` の `wasmtime run --help` でも同じ構文であることを確認しました。`ruby-4.0-wasm32-unknown-wasip1-full.tar.gz` 本体のダウンロードおよび `wasmtime` 上での実行検証は本環境では実施していません。
