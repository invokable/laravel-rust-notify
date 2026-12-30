# AGENTS.md

Laravel for Rust 向け通知チャネルを1つのcrateにまとめたパッケージです。公式が提供するメール・SMS・Slack以外のチャネルを追加します。

## まず読むもの

- スキル: [.agents/skills/developing-laravel-rust-packages/SKILL.md](.agents/skills/developing-laravel-rust-packages/SKILL.md)。フレームワークAPIを使う前に必ず読み、案内に従って同梱ドキュメント（依存バージョンと一致する公式ガイド一式）を探すこと。依存パッケージのソースコードを直接読むのは、ドキュメントで確認できない場合の最後の手段とする。
- 主に読むガイド: 同梱ドキュメントの `notifications.md`（あわせて `packages.md`、`http-client.md`、`configuration.md`、`queues.md`、`testing.md`）。パッケージチャネルの仕組み、ルート、キュー、テスト（fake）はここが正。日本語版は https://kawax.biz/jp/rust/notifications 。食い違ったら同梱版が正。
- 既存コード: `src/lib.rs`（登録）と `src/discord.rs` / `src/line.rs` / `src/telegram.rs` / `src/webhook.rs`（チャネル）。構成の参考にしてよいです。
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
