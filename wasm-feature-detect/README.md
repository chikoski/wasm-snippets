# wasm-feature-detect sample

Zenn 記事「WebAssembly でも feature detection したい」向けのサンプルです。

## ファイル構成

- `package.json`: `wasm-feature-detect` 1.10.1 を依存に追加した ESM プロジェクト定義です。
- `index.mjs`: Node.js 上で 24 種類の検出関数を実行して JSON 形式で出力します。
- `index.html`: バージョン固定の unpkg CDN URL から ESM として読み込むブラウザー向けサンプルです。

## 実行方法

```sh
npm install
npm start
```

ローカル環境では `node v23.6.1`、`npm 11.4.1`、`wasm-feature-detect 1.10.1` で `node index.mjs` の実行と 24 関数の出力を確認しました。ブラウザー上の動作確認は本環境では実施していません。

ブラウザーで `threads()` の結果を確認する場合は、HTTP レスポンスに次のヘッダーを設定したローカルサーバーから配信してください。

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```
