# wasm-snippets

このリポジトリーは、Zenn の技術記事で解説する WebAssembly 関連のサンプルコードをまとめたものです。`cargo-component` を使わず、`rustc` と `wit-bindgen`、`wasm-tools`、`wac`、`wasmtime`、`spin-sdk` などの現行ツールチェーンで構成しています。各ディレクトリーは独立したサンプルとして動作します。

## 収録サンプルと対応記事

以下は今回追加した 17 件のサンプルディレクトリーと、対応する Zenn 記事のスラッグ一覧です。各ディレクトリー直下の `README.md` には、個別のファイル構成と実行コマンドを記載しています。

| ディレクトリー | 対応する Zenn 記事スラッグ |
| --- | --- |
| `cargo-component-removal` | `cargo-component-removal` |
| `hello-world-component` | `wasm-component-hello-world` |
| `hello-world-composition` | `wasm-component-hello-world-composition` |
| `hello-world-wit-dependency` | `wasm-component-hello-world-wit-dependency` |
| `hello-world-wit-package` | `wasm-component-hello-world-wit-package` |
| `ruby-wasm-on-wasmtime` | `ruby-wasm-on-wasmtime` |
| `rust-non-web-wasm` | `cad50230beb4ca` |
| `spin-docker-hello-world` | `spin_docker_hello_world` |
| `vscode-wit-sample` | `vscode_wit_plugin` |
| `wasm-feature-detect` | `c5f2d66d40360df2dec1` |
| `wasmtime-cli-tips` | `wasmtime-cli-tips` |
| `wasmtime-component-bindgen` | `run-wasm-component-with-wasmtime-and-bindgen` |
| `wasmtime-wasi-cli` | `wasi-cli-with-wasmtime-crate` |
| `wit-101` | `webassembly-interface-type-101` |
| `wit-bindgen-ownership` | `cargo-component-ownership` |
| `wit-rust-resource` | `wit-and-rust-resource` |
| `wkg-command-101` | `wkg-command-101` |

## 検証環境

2026年12月22日時点で、手元の開発環境で以下のツールを導入済みであることを確認しています。各サンプルのビルドと検査にはこれらのバージョンを用いました。

- `rustc 1.100.1`
- `cargo 1.100.1`
- `rustup 1.29.3`
- `wasm-tools 1.258.0`
- `wac-cli 0.12.1`
- `wasmtime` CLI `29.0.1`
- `wkg 0.8.5`
- `spin 3.1.2`
- `node v23.6.1`
- `npm 11.4.1`
- `deno 2.2.4`
- `jco 1.8.1`

Rust のターゲットとして `wasm32-unknown-unknown`、`wasm32-wasip1`、`wasm32-wasip1-threads`、`wasm32-wasip2`、`wasm32-wasip3` が利用できます。`wasmtime-component-bindgen` と `wasmtime-wasi-cli` の Rust ホストクレートには `crates.io` から取得した `wasmtime 51.0.2` と `wasmtime-wasi 51.0.2` を使用しています。`wit-bindgen` クレートは `0.64.1`、`spin-sdk` は `8.0.0`、`wasm-feature-detect` は `1.10.1` です。

## ビルドとテストの基本手順

サンプルごとにディレクトリーを移動し、それぞれの `README.md` に書かれたコマンドを実行します。Rust 製 Wasm コンポーネントの基本的なビルドと検証は次の手順です。

```sh
cargo build --target wasm32-wasip2
wasm-tools validate target/wasm32-wasip2/debug/<crate>.wasm
wasm-tools component wit target/wasm32-wasip2/debug/<crate>.wasm
```

Rust ホストを含むワークスペースでは、ゲストを先にビルドしてからホストを実行します。`wasmtime-wasi-cli` と `wasmtime-component-bindgen` では次のコマンドで動作確認できます。

```sh
# wasmtime-wasi-cli の例
cargo build -p hello-wasi-cli --target wasm32-wasip2
cargo run -p wasi-cli-host -- target/wasm32-wasip2/debug/hello-wasi-cli.wasm
cargo test -p wasi-cli-host
```

コンポーネント合成の `hello-world-composition` では、`cargo build --release --target wasm32-wasip2` の後に `wac plug` または `wac compose` で合成結果を得ます。JavaScript 向けの `wasm-feature-detect` では `npm install` の後に `npm start` を実行します。WIT 定義のみの `vscode-wit-sample` や `wkg-command-101` では `wasm-tools component wit wit` で構文検査を行います。

## 検証範囲と制約

一部のツールは手元の環境に導入していないため、すべての手順をローカルで実行したわけではありません。未導入ツールと未検証項目は次の通りです。

- `docker`
- `wit-bindgen` CLI
- `wasmtime` CLI 51系と52系
- `wkg 0.16.1`
- `spin 4.3.1`
- `ruby.wasm` バイナリー実行
- ブラウザー実機での COOP および COEP 動作

`docker` が未導入のため、`spin-docker-hello-world` は `wasm32-wasip2` コンポーネントのビルドと WIT 検査までを確認しています。Docker Desktop 上でのイメージビルドと `io.containerd.spin.v2` 実行は未実施です。`wit-bindgen` CLI も未導入であり、Rust の `wit-bindgen` クレートを使用しています。`wasmtime` CLI は `29.0.1` のみ導入済みのため、51系と52系の CLI フラグ挙動はローカル実行していません。`wkg` は手元の `0.8.5` で `wkg wit build` のみ確認しており、OCI への `wkg oci push` など `0.16.1` 系の操作は公式ドキュメントとソースコードの参照にとどまります。`ruby-wasm-on-wasmtime` はスクリプトのローカル Ruby 実行とリリース構成の確認のみを行い、`ruby.wasm` 本体のダウンロード実行は行っていません。`wasm-feature-detect` は Node.js 上で 24 関数の実行を確認しましたが、ブラウザー実機検証は未実施です。

## ライセンス

このリポジトリーのライセンス条件は [LICENSE](LICENSE) を参照してください。
