# AGENTS.md

Laravel for Rust 向け通知チャネルを1つのcrateにまとめたパッケージです。公式が提供するメール・SMS・Slack以外のチャネルを追加します。

## まず読むもの

- 公式ドキュメント: [laravel/rust-framework の docs/notifications.md](https://github.com/laravel/rust-framework/blob/0.x/docs/notifications.md)（`0.x` ブランチ）。パッケージチャネルの仕組み、ルート、キュー、テスト（fake）はここが正です。
- 既存コード: `src/lib.rs`（登録）と `src/discord.rs` / `src/line.rs` / `src/telegram.rs`（チャネル）。構成の参考にしてよいです。
- 追加するチャネル側の仕様は、そのサービスの公式ドキュメントで最新情報を確認してください。文字数制限などの上限は公式の値を使い、送信前チェック（`check`）に入れること。

## 構成

- チャネルは `src/{channel}.rs` に1ファイル。チャネル型（ユニット構造体）とメッセージ型を置き、メッセージは Serialize/Deserialize 可能にする（キュー保存のため）。ペイロード組み立てはテスト可能な関数に分ける（既存チャネルの形に合わせる）。
- チャネルごとに Cargo feature を切り、`default` に含める。`src/lib.rs` で `#[cfg(feature = "...")]` 付きでモジュールと再エクスポートを行う。
- 追加の依存が必要な場合は feature に紐付けて optional にする。

## 環境変数

- トークン類は `{CHANNEL}_...`（大文字、例: `LINE_CHANNEL_ACCESS_TOKEN`、`TELEGRAM_BOT_TOKEN`）。設定は `NotificationsServiceProvider` の config discover 経由で読み、未設定時は送信時にエラーにする（既存チャネルと同じ）。
- README の表にチャネル名・ルート・設定・制限を追加する。

## テスト

Rust stable で、CIと同じコマンドを通すこと:

```shell
cargo fmt --check
cargo clippy --all-features --all-targets -- -D warnings
cargo test --all-features
cargo check --no-default-features
```

ペイロード組み立てと制限チェックのモックテストをチャネルファイル内の `#[cfg(test)]` に書く。実APIへの実送信確認はメンテナーが行うので、PR本文にアカウント・トークン発行手順を書くこと。

## ルール

- 変更はこのリポジトリ内のみ。
- バージョン（`Cargo.toml` の `version`）を上げない。リリースは別途確認してから行う。
- 既存チャネルの挙動を変えない。必要な場合は理由をPR本文に書く。
