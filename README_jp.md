# portfind

Linuxでポート番号とアプリ名を双方向検索できるCLIツール。

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/portfind)](https://crates.io/crates/portfind)

- 🇺🇸 [English](README.md)

## 📖 概要

**portfind** は、Linuxシステム上でどのプロセスがどのポートを使用しているかを素早く特定するためのコマンドラインツールです。双方向の検索をサポートしています：

- **ポート → プロセス**: 特定のポートを使用しているアプリケーションを検索
- **プロセス → ポート**: 特定のアプリケーションが使用しているすべてのポートを検索
- **全ポート一覧**: アクティブなポート接続をすべて表示

### 主な機能

- 🔍 **双方向検索**: ポート番号またはアプリ名で検索
- 📋 **プロセスマネージャー検出**: systemd、Docker、Podman、Cronで管理されているプロセスを識別
- ⚠️ **安全なkill警告**: 管理プロセスの誤終了を防止する便利な警告
- 🎯 **部分一致検索**: 部分一致による柔軟な検索をサポート
- 📊 **綺麗なテーブル出力**: すべての重要情報を整形して表示

## 🚀 インストール

### ソースから

```bash
git clone https://github.com/tanep3/portfind.git
cd portfind
cargo install --path .
```

### 動作要件

- Rust 1.70以降
- Linux OS
- `ss` コマンド（ほとんどのLinuxディストリビューションに標準搭載）

## 📚 使い方

### 基本構文

```bash
portfind [OPTIONS] [APP_NAME]
```

### ポート番号で検索

特定のポートを使用しているアプリケーションを検索：

```bash
portfind --port 8080
# または短縮形
portfind -p 80
```

**出力例:**
```
+-------+------+----------+---------------------------------+------+---------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER | MANAGER |
+-------+------+----------+---------------------------------+------+---------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane | -       |
+-------+------+----------+---------------------------------+------+---------+
```

### アプリ名で検索

アプリケーションが使用しているすべてのポートを検索（部分一致をサポート）：

```bash
portfind node
portfind nginx
```

**出力例:**
```
+-------+---------+----------+---------------------------------+------+---------+
| PORT  | PID     | PROCESS  | COMMAND                         | USER | MANAGER |
+-------+---------+----------+---------------------------------+------+---------+
| 8080  | 12345   | node     | /usr/bin/node server.js        | tane | -       |
| 3000  | 12346   | node     | /usr/bin/node next dev         | tane | -       |
| 5679  | 1581    | node     | node /usr/local/bin/n8n        | tane | docker  |
+-------+---------+----------+---------------------------------+------+---------+
```

### 全ポート一覧

アクティブなポートと関連するプロセスをすべて表示：

```bash
portfind --list
# または短縮形
portfind -l
```

**出力例:**
```
+-------+------+----------+---------------------------------+----------+----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER     | MANAGER  |
+-------+------+----------+---------------------------------+----------+----------+
| 22    | 788  | sshd     | sshd: /usr/sbin/sshd -D         | root     | systemd  |
| 80    | 789  | nginx    | nginx: master process           | root     | systemd  |
| 443   | 790  | nginx    | nginx: worker process           | www-data | systemd  |
| 3000  | 12346 | node     | /usr/bin/node next dev         | tane     | -        |
| 8080  | 12345 | node     | /usr/bin/node server.js        | tane     | -        |
+-------+------+----------+---------------------------------+----------+----------+
```

### プロセスの終了

検索してプロセスを終了（安全な警告付き）：

```bash
portfind -p 8080 --kill
```

プロセスがsystemdや他のマネージャーで管理されている場合、警告が表示されます：

```
⚠️  警告: プロセス789 (nginx.service) はsystemdによって管理されています

  このプロセスを直接killすると、systemdが自動的に再起動します。

  推奨コマンド:
    sudo systemctl stop nginx.service      # サービス停止
    sudo systemctl disable nginx.service   # 自動起動無効化
    sudo systemctl status nginx.service    # ステータス確認

  それでも直接killしますか？ (y/N):
```

## 📋 オプション

| オプション | 短縮形 | 説明 |
|----------|--------|------|
| `--help` | `-h` | ヘルプメッセージを表示 |
| `--list` | `-l` | 全てのアクティブなポートを一覧表示 |
| `--port <PORT>` | `-p` | ポート番号で検索 |
| `--kill` | `-k` | 見つかったプロセスを終了 |
| `<APP_NAME>` | - | アプリ名で検索（部分一致） |

## 🏗️ アーキテクチャ

### プロセスマネージャー

**portfind** は以下のプロセス管理を検出・警告できます：

- **systemd**: システムサービスとユーザーサービス
- **Docker**: コンテナ化されたアプリケーション
- **Podman**: Podmanコンテナ
- **Cron**: スケジュールされたタスク

### 技術的実装

- **ポート情報**: ソケット情報を取得するために `ss` コマンドを使用
- **プロセス詳細**: 最大の信頼性のために `/proc/[pid]/*` を直接読み込み
- **マネージャー検出**: プロセスマネージャーを特定するために `/proc/[pid]/cgroup` を分析
- **ユーザー情報**: ユーザー詳細のために `/etc/passwd` を解析

### なぜこのアプローチか？

コマンド出力の解析のみに頼るのではなく、**portfind** は以下を組み合わせます：
- `ss` コマンドによるソケット情報（安定して信頼性が高い）
- 直接的な `/proc` ファイルシステムアクセスによるプロセス詳細（OS非依存で信頼性が高い）

これにより、信頼性と保守性のバランスが取れています。

## 🔧 開発

### ビルド

```bash
cargo build --release
```

バイナリは `./target/release/portfind` に生成されます。

### テスト実行

```bash
cargo test
```

### コード品質

プロジェクトで使用しているもの：
- **clap** 4.x CLI引数解析
- **tabled** 0.15.x 整形テーブル出力
- **thiserror** 1.x 構造化エラーハンドリング
- **nix** 0.28.x シグナルハンドリング

## 📊 出力フィールド

| フィールド | 説明 |
|----------|------|
| **PORT** | 使用中のポート番号 |
| **PID** | プロセスID |
| **PROCESS** | プロセス名 |
| **COMMAND** | 完全なコマンドライン |
| **USER** | プロセスを実行しているユーザー |
| **MANAGER** | プロセスマネージャー (systemd/docker/podman/cron/-) |

## 🐛 トラブルシューティング

### ポートが見つからない

「使用中のポートはありません」や「ポートが見つかりません」と表示される場合：

1. root権限で実行: `sudo portfind -l`
2. プロセスが実際にリッスンしているか確認: `ss -tulpn`
3. ポートが範囲内か確認 (1-65535)

### 権限拒否

一部のプロセス情報には高い権限が必要です：

```bash
sudo portfind -l
```

### コマンドが見つからない

`ss` コマンドがインストールされているか確認：

```bash
# Ubuntu/Debian
sudo apt install iproute2

# RHEL/CentOS
sudo yum install iproute
```

## 🤝 コントリビューション

コントリビューションを歓迎します！お気軽にプルリクエストを送ってください。

## 📄 ライセンス

このプロジェクトはMITライセンスの下でライセンスされています - 詳細は [LICENSE](LICENSE) ファイルを確認してください。

## 🙏 謝辞

Linux開発者コミュニティのために愛を込めて構築しました。
