# wakeonlan

[![Backend CI](https://github.com/staka-devs/wakeonlan/actions/workflows/backend.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/backend.yml)
[![Frontend CI](https://github.com/staka-devs/wakeonlan/actions/workflows/frontend.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/frontend.yml)
[![CD](https://github.com/staka-devs/wakeonlan/actions/workflows/cd.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/cd.yml)

ブラウザから LAN 内のマシンに Wake-on-LAN パケットを送信して起動できる Web 管理ツールです。Rust バックエンドと React フロントエンドで構成されています。

> English version: [README.md](README.md)

## 概要

MACアドレスを登録したマシンに対して、ブラウザから Wake-on-LAN マジックパケットを送信できます。ping によるオンライン状態のリアルタイム確認や、起動試行の履歴管理にも対応しています。

### 主な機能

- **マシン管理** — 名前・MACアドレス・ブロードキャストアドレス・WoL ポート・説明などを登録・編集・削除
- **Wake-on-LAN 送信** — 登録済みマシンに UDP マジックパケットを送信して電源を入れる
- **ステータス確認** — `check_host` を設定したマシンに ICMP ping を打ち、オンライン/オフラインをリアルタイム表示
- **起動履歴** — WoL 送信の成否を記録し、最大 100 件の履歴を閲覧可能
- **多言語対応** — 日本語 / 英語の UI 切り替えに対応

### スタック

| レイヤー | 技術 |
|---|---|
| フロントエンド | React 19 + TypeScript + Vite + Tailwind CSS |
| バックエンド | Rust + Axum + SeaORM |
| データベース | PostgreSQL 16 |
| コンテナ | Docker Compose |

### アーキテクチャ

```mermaid
flowchart LR
    Browser(["ブラウザ<br/>port 8082"])
    Backend["バックエンド (Rust/Axum)<br/>port 8081"]
    DB[("PostgreSQL<br/>port 5433")]
    Machines(["LAN 内マシン"])

    Browser -->|HTTP REST| Backend
    Backend -->|SeaORM / SQL| DB
    Backend -->|UDP マジックパケット| Machines
    Backend -.->|ICMP ping| Machines
```

バックエンドは `network_mode: host` で動作するため、Tailscale などのホストネットワーク越しにも WoL パケットを届けられます。

## クイックスタート

```bash
docker compose up -d
```

起動後、`http://localhost:8082` にアクセスしてください。

## テスト

### バックエンド

通常のバックエンドテストを実行:

```bash
cd backend
cargo test
```

ドメインバリデーション・アプリケーション層ユースケース・HTTP ハンドラ・ルーターの動作をカバーしています。

### フロントエンド

コンポーネントおよび API クライアントのテストを実行:

```bash
cd frontend
npm run test:run
```

ビルド確認:

```bash
cd frontend
npm run build
```

### リポジトリ統合テスト（実 PostgreSQL 使用）

リポジトリ層のテストは実際の PostgreSQL インスタンスを使用しますが、メインの DB にデータを書き込んで後で削除するのではなく、テストごとに専用の一時 DB を作成・削除する方式を採っています。

各テストの流れ:

1. `TEST_DATABASE_URL` または `DATABASE_URL` を使って PostgreSQL に接続
2. そのテスト専用の一時データベースを作成
3. 一時データベースに対してマイグレーションを実行
4. リポジトリテストを実行
5. `DROP DATABASE ... WITH (FORCE)` で一時データベースごと削除

一時 DB 作成後にセットアップが失敗した場合も、ベストエフォートでクリーンアップを行います。

まず PostgreSQL を起動してください（docker compose のデータベースサービスを使う場合）:

```bash
docker compose up -d db
```

次に、オプトイン指定した統合テストを実行:

```bash
cd backend
cargo test -- --ignored
```

デフォルトでは `127.0.0.1:5433` の PostgreSQL に接続します（[docker-compose.yml](docker-compose.yml) のポート設定と一致）。`TEST_DATABASE_URL` 環境変数で上書き可能です。
