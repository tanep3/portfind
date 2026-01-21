# portfind 要件定義書

| バージョン | 日付 | 作成者 | ステータス |
|-----------|------|--------|----------|
| 1.3 | 2026-01-21 | - | ドラフト（追加版） |

---

## 1. プロジェクト概要

### 1.1 目的
Linux環境で動作する、**ポート番号とアプリ名を双方向に検索できるCLIツール**を開発する。開発者がポートの使用状況を素早く確認し、問題のあるプロセスを特定・終了できるようにする。

### 1.2 対象環境
- **OS**: Linux専用
- **アーキテクチャ**: x86_64, ARM64
- **依存**: システムコマンド `ss`, `systemctl` を使用

### 1.3 言語・技術スタック
- **言語**: Rust (stable)
- **CLIライブラリ**: clap 4.x
- **テーブル表示**: tabled 0.15.x
- **エラーハンドリング**: thiserror 1.x

---

## 2. 機能要件

### 2.1 基本検索機能

#### 🔍 2.1.1 ポート番号 → アプリ名検索

**使用例**:
```bash
portfind --port 8080
portfind -p 80
```

**出力形式**:
```
+-------+------+----------+---------------------------------+--------------+-----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | MANAGER   |
+-------+------+----------+---------------------------------+--------------+-----------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | -         |
+-------+------+----------+---------------------------------+--------------+-----------+
```

**要件**:
- ポート番号が見つからない場合: "指定されたポート8080は使用されていません" と表示して終了コード1
- TCP/UDP両方を検索対象にする
- **MANAGER列**でプロセス管理元を表示（systemd/docker/podman/cron/-）

---

#### 🔍 2.1.2 アプリ名 → ポート番号検索

**使用例**:
```bash
# フラグなし = アプリ名検索（部分一致）
portfind node
portfind nginx
```

**出力形式**:
```
+----------+------+-------+---------------------------------+--------------+-----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER         | MANAGER   |
+----------+------+-------+---------------------------------+--------------+-----------+
| node     | 12345| 8080  | /usr/bin/node server.js        | tane         | -         |
| node     | 12346| 3000  | /usr/bin/node next dev         | tane         | -         |
| nginx    | 789  | 80    | nginx: master process           | root         | systemd   |
+----------+------+-------+---------------------------------+--------------+-----------+
```

**要件**:
- **部分一致検索**（"node" で "nodemon" もヒット）
- アプリ名が見つからない場合: "指定されたアプリ名のプロセスが見つかりません" と表示して終了コード1
- **MANAGER列**でプロセス管理元を表示（systemd/docker/podman/cron/-）

---

#### 📋 2.1.3 ポート一覧表示（--list）

**使用例**:
```bash
portfind --list
portfind -l
```

**出力形式**:
```
+-------+------+----------+---------------------------------+--------------+-----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | MANAGER   |
+-------+------+----------+---------------------------------+--------------+-----------+
| 22    | 788  | sshd     | sshd: /usr/sbin/sshd -D        | root         | systemd   |
| 80    | 789  | nginx    | nginx: master process           | root         | systemd   |
| 443   | 790  | nginx    | nginx: worker process           | www-data     | systemd   |
| 3000  | 12346| node     | /usr/bin/node next dev         | tane         | -         |
| 5000  | 999  | python   | python app.py                   | tane         | docker    |
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | -         |
+-------+------+----------+---------------------------------+--------------+-----------+
```

**要件**:
- `ss -tulpn` で取得した全ての使用中ポートを表示
- ポート番号順（昇順）でソート
- ポートが使用されていない場合: "使用中のポートはありません" と表示して終了コード0
- 全てのプロセス情報（PID、プロセス名、コマンド、ユーザー、管理元）を含める
- 複数のプロセスが同じポートを使用している場合、別行で表示

**注意点**:
- `--kill` と同時に使用することはできない（エラー: "--list と --kill は同時に使用できません"）

---

### 2.2 プロセス終了機能

#### ⚡ 2.2.1 プロセスキル（--kill）

**使用例**:
```bash
portfind -p 8080 --kill
portfind node --kill
```

**要件**:
- 単一プロセスの場合: 即座にkill（ただしsystemd管理の場合は警告）
- 複数プロセスの場合: ユーザーにどのプロセスをkillするか確認する
- kill実行前: "プロセス [PID] [PROCESS] を終了します。よろしいですか？ (y/N):" と確認
- kill成功: "✓ プロセス [PID] を正常に終了しました"
- kill失敗: エラーメッセージを表示して終了コード1
- `--list` と同時に使用することはできない

---

#### ⚠️ 2.2.2 systemd管理プロセスの警告

**機能説明**: プロセスがsystemdによって管理されている場合、**警告を表示して推奨コマンドを案内する**。

**検出と表示**:
- 検索結果のMANAGER列で即座に分かるように表示
- kill実行時には以下の警告メッセージを表示

**警告メッセージ例**:
```
⚠️  警告: プロセス789 (nginx) は systemd によって管理されています
    
    このプロセスを直接killすると、systemdが自動的に再起動します。
    
    推奨コマンド:
      sudo systemctl stop nginx.service      # サービス停止
      sudo systemctl disable nginx.service   # 自動起動無効化
      sudo systemctl status nginx.service    # ステータス確認
    
    それでも直接killしますか？ (y/N):
```

**要件**:
- systemd管理下と判定した場合、警告を表示
- 推奨コマンド（systemctl）を表示
- ユーザーが 'y' を入力した場合のみkill実行
- 検索結果でsystemd管理かどうかが一目で分かるようにする（MANAGER列）

---

#### ⚠️ 2.2.3 Dockerコンテナプロセスの警告

**機能説明**: プロセスがDockerコンテナ内で動作している場合、**警告を表示して推奨コマンドを案内する**。

**検出と表示**:
- 検索結果のMANAGER列で即座に分かるように表示（"docker"）
- kill実行時には以下の警告メッセージを表示

**警告メッセージ例**:
```
⚠️  警告: プロセス999 (python) は Docker コンテナ内で動作しています
    
    このプロセスを直接killすると、Dockerが自動的に再起動する可能性があります。
    
    推奨コマンド:
      docker stop abc123def456           # コンテナ停止
      docker rm abc123def456             # コンテナ削除
      docker ps -a                       # コンテナ一覧
      docker logs abc123def456           # ログ確認
    
    それでも直接killしますか？ (y/N):
```

**要件**:
- Dockerコンテナ内プロセスと判定した場合、警告を表示
- container IDを抽出して表示
- 推奨コマンド（dockerコマンド）を表示
- ユーザーが 'y' を入力した場合のみkill実行

---

#### ⚠️ 2.2.4 Podmanコンテナプロセスの警告

**機能説明**: プロセスがPodmanコンテナ内で動作している場合、**警告を表示して推奨コマンドを案内する**。

**検出と表示**:
- 検索結果のMANAGER列で即座に分かるように表示（"podman"）
- kill実行時には以下の警告メッセージを表示

**警告メッセージ例**:
```
⚠️  警告: プロセス456 (node) は Podman コンテナ内で動作しています
    
    このプロセスを直接killすると、Podmanが自動的に再起動する可能性があります。
    
    推奨コマンド:
      podman stop abc123def456           # コンテナ停止
      podman rm abc123def456             # コンテナ削除
      podman ps -a                      # コンテナ一覧
      podman logs abc123def456           # ログ確認
    
    それでも直接killしますか？ (y/N):
```

**要件**:
- Podmanコンテナ内プロセスと判定した場合、警告を表示
- container IDを抽出して表示
- 推奨コマンド（podmanコマンド）を表示
- ユーザーが 'y' を入力した場合のみkill実行

---

#### ⚠️ 2.2.5 Cronジョブの警告

**機能説明**: プロセスがcronジョブによって実行されている場合、**警告を表示する**。

**検出と表示**:
- 検索結果のMANAGER列で即座に分かるように表示（"cron"）
- kill実行時には以下の警告メッセージを表示

**警告メッセージ例**:
```
⚠️  注意: プロセス111 (backup) は cron ジョブの可能性があります
    
    このプロセスをkillしても、次回のスケジュールで再実行される可能性があります。
    
    確認方法:
      crontab -l                      # cronジョブ一覧
      cat /var/log/cron.log           # cronログ
    
    現在のプロセスを終了しますか？ (y/N):
```

**要件**:
- Cronプロセスと判定した場合、警告を表示
- 確認方法（crontab、ログ）を表示
- ユーザーが 'y' を入力した場合のみkill実行
- cronジョブの一括停止は推奨しない（個別管理が困難なため）

---

### 2.3 ヘルプ表示

#### ❓ 2.3.1 --help / -h

**表示内容**:
```
portfind - ポート番号とアプリ名を双方向検索するCLIツール

使用法:
    portfind [OPTIONS] [APP_NAME]

検索モード:
    portfind --list / -l             使用中のポートを一覧表示
    portfind --port <PORT>            ポート番号を指定してプロセスを検索
    portfind [APP_NAME]               アプリ名（部分一致）を指定して検索

オプション:
    -l, --list                       使用中のポートを一覧表示
    -p, --port <PORT>                ポート番号を指定
    -k, --kill                       検索結果のプロセスを終了
    -h, --help                       このヘルプメッセージを表示
    -V, --version                    バージョン情報を表示

例:
    # 使用中のポートを一覧表示
    portfind --list

    # ポート8080を使用しているプロセスを検索
    portfind -p 8080

    # "node" を含むプロセスを検索
    portfind node

    # ポート3000のプロセスを終了
    portfind -p 3000 --kill
```

---

### 2.4 表示情報

#### 📊 2.4.1 必須項目

| 項目 | 説明 | 例 |
|------|------|-----|
| PORT | 使用しているポート番号 | 8080, -（ポート未使用） |
| PID | プロセスID | 12345 |
| PROCESS | プロセス名 | node, nginx, python3 |
| MANAGER | プロセス管理元 | systemd, docker, podman, cron, - |

#### 📊 2.4.2 追加項目

| 項目 | 説明 | 例 |
|------|------|-----|
| COMMAND | 完全コマンドライン | /usr/bin/node server.js |
| USER | ユーザー名（rootの場合"root"） | tane, root |

---

## 3. 非機能要件

### 3.1 性能要件
- 検索処理: **500ms以内**に結果を表示
- プロセス数: 1000プロセス以上が存在する環境でも動作

### 3.2 セキュリティ要件
- プロセスキル: 自分のプロセス以外はroot権限が必要
- エラーメッセージ: センシティブ情報を表示しない

### 3.3 ユーザビリティ要件
- エラーメッセージ: 日本語で分かりやすく
- テーブル表示: 端末幅に合わせて自動調整
- **管理元（systemd/docker/podman/cron）プロセスは検索結果で一目で分かるようにする**

### 3.4 互換性要件
- **OS**: Linuxのみ
- **依存コマンド**: `ss`, `systemctl` （システム標準搭載）
- **Rustバージョン**: 1.70.0+

### 3.5 信頼性要件
- 終了コード:
  - **0**: 正常終了
  - **1**: エラー（プロセス未検出、kill失敗など）

---

## 4. 技術仕様

### 4.1 アーキテクチャ

```
portfind/
├── src/
│   ├── main.rs              # CLIエントリーポイント
│   ├── cli.rs               # コマンドライン引数パース
│   ├── search.rs            # 検索ロジック
│   ├── process_info.rs      # プロセス情報収集
│   ├── killer.rs            # プロセスキル機能
│   ├── output.rs            # 出力表示
│   └── error.rs             # エラー定義
├── Cargo.toml
└── README.md
```

### 4.2 データ構造

```rust
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub user: String,
    pub process_name: String,
    pub command: String,
    pub ports: Vec<PortInfo>,
    
    // systemd
    pub is_systemd_managed: bool,  // systemd管理下かどうか
    pub systemd_service: Option<String>,  // systemdサービス名
    
    // docker
    pub is_docker_container: bool,        // Dockerコンテナ内かどうか
    pub docker_container_id: Option<String>,  // Docker container ID
    
    // podman
    pub is_podman_container: bool,        // Podmanコンテナ内かどうか
    pub podman_container_id: Option<String>,  // Podman container ID
    
    // cron
    pub is_cron_job: bool,                // cronジョブかどうか
}

// 管理元の表示
impl ProcessInfo {
    pub fn manager_display(&self) -> String {
        let mut managers = vec![];
        if self.is_systemd_managed {
            managers.push("systemd".to_string());
        }
        if self.is_docker_container {
            managers.push("docker".to_string());
        }
        if self.is_podman_container {
            managers.push("podman".to_string());
        }
        if self.is_cron_job {
            managers.push("cron".to_string());
        }
        if managers.is_empty() {
            "-".to_string()
        } else {
            managers.join("+")
        }
    }
}

#[derive(Debug, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub protocol: String, // "TCP" or "UDP"
    pub state: String,    // "LISTEN", "ESTABLISHED", etc.
}
```

### 4.3 外部コマンド使用

| コマンド | 用途 | 使用箇所 |
|----------|------|----------|
| `ss -tulpn` | TCP/UDPポート情報収集 | ポート→プロセスマッピング |
| `systemctl status <pid>` | systemdサービス判定 | systemd検出 |
| `kill <pid>` | プロセス終了 | --kill機能 |

### 4.4 /proc ファイルシステム使用

| パス | 用途 |
|------|------|
| `/proc/<pid>/status` | プロセス名、UID |
| `/proc/<pid>/cmdline` | 完全コマンドライン |
| `/proc/<pid>/cgroup` | systemd/Docker/Podman管理判定 |
| `/proc/<pid>/comm` | プロセス名（cron判定） |
| `/proc/<pid>/stat` | 親プロセスID |

### 4.5 依存ライブラリ

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
tabled = "0.15"
thiserror = "1"

[dev-dependencies]
assert_cmd = "2"  # CLIテスト
predicates = "3"   # アサーション
```

---

## 5. 使用例

### 📝 5.1 ポート検索（通常プロセス）
```bash
$ portfind -p 8080
+-------+------+----------+---------------------------------+--------------+-----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | MANAGER   |
+-------+------+----------+---------------------------------+--------------+-----------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | -         |
+-------+------+----------+---------------------------------+--------------+-----------+
```

### 📝 5.2 アプリ名検索（systemd管理プロセスを含む）
```bash
$ portfind node
+----------+------+-------+---------------------------------+--------------+-----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER         | MANAGER   |
+----------+------+-------+---------------------------------+--------------+-----------+
| node     | 12345| 8080  | /usr/bin/node server.js        | tane         | -         |
| node     | 12346| 3000  | /usr/bin/node next dev         | tane         | -         |
+----------+------+-------+---------------------------------+--------------+-----------+

$ portfind nginx
+----------+------+-------+----------------------------------+----------+----------+
| PROCESS  | PID  | PORT  | COMMAND                          | USER     | MANAGER  |
+----------+------+-------+----------------------------------+----------+----------+
| nginx    | 789  | 80    | nginx: master process           | root     | systemd  |
| nginx    | 790  | -     | nginx: worker process           | www-data | systemd  |
+----------+------+-------+----------------------------------+----------+----------+
```

### 📝 5.3 プロセスキル（通常プロセス）
```bash
$ portfind -p 3000 --kill
+-------+------+----------+---------------------------------+--------------+-----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | MANAGER   |
+-------+------+----------+---------------------------------+--------------+-----------+
| 3000  | 12346| node     | /usr/bin/node next dev         | tane         | -         |
+-------+------+----------+---------------------------------+--------------+-----------+

プロセス 12346 (node) を終了します。よろしいですか？ (y/N): y
✓ プロセス 12346 を正常に終了しました
```

### 📝 5.4 プロセスキル（systemd管理）
```bash
$ portfind nginx --kill
+----------+------+-------+----------------------------------+----------+----------+
| PROCESS  | PID  | PORT  | COMMAND                          | USER     | MANAGER  |
+----------+------+-------+----------------------------------+----------+----------+
| nginx    | 789  | 80    | nginx: master process           | root     | systemd  |
| nginx    | 790  | -     | nginx: worker process           | www-data | systemd  |
+----------+------+-------+----------------------------------+----------+----------+

どのプロセスを終了しますか？ (PIDを入力、複数指定はカンマ区切り): 789

⚠️  警告: プロセス789 (nginx) は systemd によって管理されています
    
    このプロセスを直接killすると、systemdが自動的に再起動します。
    
    推奨コマンド:
      sudo systemctl stop nginx.service      # サービス停止
      sudo systemctl disable nginx.service   # 自動起動無効化
      sudo systemctl status nginx.service    # ステータス確認
    
    それでも直接killしますか？ (y/N): n
終了をキャンセルしました
```

### 📝 5.5 Dockerコンテナ内プロセスの検索
```bash
$ portfind -p 5000
+----------+------+-------+---------------------------------+---------+---------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER |
+----------+------+-------+---------------------------------+---------+---------+
| python   | 999  | 5000  | python app.py                   | tane    | docker  |
+----------+------+-------+---------------------------------+---------+---------+

$ portfind -p 5000 --kill
+----------+------+-------+---------------------------------+---------+---------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER |
+----------+------+-------+---------------------------------+---------+---------+
| python   | 999  | 5000  | python app.py                   | tane    | docker  |
+----------+------+-------+---------------------------------+---------+---------+

⚠️  警告: プロセス999 (python) は Docker コンテナ内で動作しています

    このプロセスを直接killすると、Dockerが自動的に再起動する可能性があります。

    推奨コマンド:
      docker stop abc123def456           # コンテナ停止
      docker rm abc123def456             # コンテナ削除

    それでも直接killしますか？ (y/N): n
終了をキャンセルしました
```

### 📝 5.6 Podmanコンテナ内プロセスの検索
```bash
$ portfind node
+----------+------+-------+---------------------------------+---------+----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER  |
+----------+------+-------+---------------------------------+---------+----------+
| node     | 456  | 8080  | /usr/bin/node server.js         | tane    | podman   |
+----------+------+-------+---------------------------------+---------+----------+

$ portfind node --kill
+----------+------+-------+---------------------------------+---------+----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER  |
+----------+------+-------+---------------------------------+---------+----------+
| node     | 456  | 8080  | /usr/bin/node server.js         | tane    | podman   |
+----------+------+-------+---------------------------------+---------+----------+

⚠️  警告: プロセス456 (node) は Podman コンテナ内で動作しています

    このプロセスを直接killすると、Podmanが自動的に再起動する可能性があります。

    推奨コマンド:
      podman stop def456ghi789           # コンテナ停止
      podman rm def456ghi789             # コンテナ削除

    それでも直接killしますか？ (y/N): n
終了をキャンセルしました
```

### 📝 5.7 Cronジョブの検索
```bash
$ portfind backup
+----------+------+-------+---------------------------------+---------+---------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER |
+----------+------+-------+---------------------------------+---------+---------+
| backup   | 111  | -     | /usr/bin/backup.sh --full       | root    | cron    |
+----------+------+-------+---------------------------------+---------+---------+

$ portfind backup --kill
+----------+------+-------+---------------------------------+---------+---------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER    | MANAGER |
+----------+------+-------+---------------------------------+---------+---------+
| backup   | 111  | -     | /usr/bin/backup.sh --full       | root    | cron    |
+----------+------+-------+---------------------------------+---------+---------+

⚠️  注意: プロセス111 (backup) は cron ジョブの可能性があります

    このプロセスをkillしても、次回のスケジュールで再実行される可能性があります。

    確認方法:
      crontab -l                      # cronジョブ一覧
      cat /var/log/cron.log           # cronログ

    現在のプロセスを終了しますか？ (y/N): y
✓ プロセス 111 を正常に終了しました
```

### 📝 5.8 ポート一覧表示

```bash
$ portfind --list
+-------+------+----------+---------------------------------+--------------+-----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | MANAGER   |
+-------+------+----------+---------------------------------+--------------+-----------+
| 22    | 788  | sshd     | sshd: /usr/sbin/sshd -D        | root         | systemd   |
| 80    | 789  | nginx    | nginx: master process           | root         | systemd   |
| 443   | 790  | nginx    | nginx: worker process           | www-data     | systemd   |
| 3000  | 12346| node     | /usr/bin/node next dev         | tane         | -         |
| 5000  | 999  | python   | python app.py                   | tane         | docker    |
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | -         |
+-------+------+----------+---------------------------------+--------------+-----------+
```

```bash
$ portfind -l
使用中のポートはありません
```

### 📝 5.9 --listと--killの併用エラー

```bash
$ portfind --list --kill
エラー: --list と --kill は同時に使用できません

使用法:
    portfind [OPTIONS] [APP_NAME]

詳細:
    portfind --help
```

---

## 6. 実装計画

### Phase 1: 基本検索機能（MVP）🎯
- [ ] CLI引数パース（clap設定）
- [ ] ポート→プロセス検索
- [ ] アプリ名→プロセス検索
- [ ] ポート一覧表示（--list / -l）
- [ ] テーブル表示（MANAGER列を含む）

### Phase 2: プロセス情報収集 🔧
- [ ] `/proc` からのプロセス情報取得
- [ ] `ss` コマンドによるポートマッピング
- [ ] ユーザー名取得
- [ ] systemd管理判定（/proc/<pid>/cgroup）
- [ ] Dockerコンテナ検出（/proc/<pid>/cgroup）
- [ ] Podmanコンテナ検出（/proc/<pid>/cgroup）
- [ ] Cronプロセス検出（/proc/<pid>/comm）

### Phase 3: プロセスキル機能 ⚡
- [ ] `--kill` フラグ実装
- [ ] 確認プロンプト
- [ ] kill実行ロジック
- [ ] systemd管理プロセスの警告表示
- [ ] Dockerコンテナプロセスの警告表示
- [ ] Podmanコンテナプロセスの警告表示
- [ ] Cronジョブの警告表示

### Phase 4: 仕上げ ✨
- [ ] エラーハンドリング強化
- [ ] ヘルプメッセージ整備
- [ ] テスト（ユニットテスト、統合テスト）
- [ ] ドキュメント作成

### Phase 5: パッケージング 📦
- [ ] Cargoリリース準備
- [ ] README.md作成

---

## 7. 除外項目

以下は今回のスコープから除外する：

- ❌ Windows/macOS対応
- ❌ JSON出力形式
- ❌ リアルタイム監視機能
- ❌ 履歴機能
- ❌ 設定ファイル管理
- ❌ 色付き出力
- ❌ containerd検出（Docker/Podmanでカバー）

---

## 8. リスクと対策

| リスク | 影響 | 対策 |
|--------|------|------|
| `ss` コマンドがインストールされていない | 機能不能 | エラーメッセージ表示 |
| root権限なしで他ユーザープロセスをkillしようとする | 失敗 | 適切な権限エラーを表示 |
| systemdのバージョン差異 | 検出不能 | 複数の方法を試行（cgroup、systemctl） |
| 大量プロセス環境での性能低下 | 使用感悪化 | 並列処理を検討 |
| Dockerのrestartポリシーによる再起動 | 意図せずプロセスが復活 | 警告表示＋dockerコマンド案内 |
| Podmanのrestartポリシーによる再起動 | 意図せずプロセスが復活 | 警告表示＋podmanコマンド案内 |
| Cronジョブの再実行 | 意図せずプロセスが復活 | 警告表示＋注意喚起 |
| `--list`で大量のポートが表示される場合 | 読みづらい | ページャー（less等）の使用を推奨 |

---

## 変更履歴

| バージョン | 日付 | 変更内容 |
|-----------|------|----------|
| 1.0 | 2026-01-21 | 初版作成 |
| 1.1 | 2026-01-21 | アプリ名をportfindに変更、SYSTEMD列を必須項目に追加、systemd警告をB案に変更 |
| 1.2 | 2026-01-21 | Docker/Podman/Cron検出を追加、MANAGER列に変更、kill時の警告を拡充 |
| 1.3 | 2026-01-21 | ポート一覧表示（--list / -l）オプションを追加 |

---

## 付録A: プロセス管理元検出ロジック詳細

### A.1 /proc/<pid>/cgroup 解析

**目的**: systemd/Docker/Podmanコンテナの検出に使用する

#### cgroup v2形式
```
# systemd管理プロセス
0::/system.slice/nginx.service

# Dockerコンテナ（systemd driver）
0::/system.slice/docker-abc123def456.scope

# Dockerコンテナ（cgroupfs driver）
0::/docker/abc123def456

# Podmanコンテナ（rootless）
0::/user.slice/user-1000.slice/libpod_parent/container_12345

# ユーザーセッション
0::/user.slice/user-1000.slice/session-1.scope
```

#### cgroup v1形式
```
# systemd管理プロセス
1:name=systemd:/system.slice/nginx.service

# Dockerコンテナ（systemd driver）
1:name=systemd:/docker/abc123def456.scope

# Dockerコンテナ（cgroupfs driver）
12:pids:/docker/abc123def456

# Podmanコンテナ
10:memory:/user.slice/user-1000.slice/libpod_parent/container_12345
```

---

### A.2 systemd管理判定

#### 判定条件
```rust
// cgroupパスに "/system.slice/" が含まれ、かつ
// "docker-" や "libpod_parent" を含まない場合 → systemd管理
if cgroup.contains("/system.slice/") 
    && !cgroup.contains("docker-") 
    && !cgroup.contains("libpod_parent") {
    // サービス名を抽出: "system.slice/nginx.service" → "nginx.service"
    is_systemd_managed = true;
    systemd_service = extract_service_name(cgroup);
}
```

#### サービス名抽出
- パターン: `/system.slice/<service_name>.service` → `<service_name>.service`
- パターン: `/system.slice/docker-<id>.scope` → 除外（Docker）

---

### A.3 Dockerコンテナ検出

#### 判定条件
```rust
// cgroupパスに "/docker/" または "docker-" を含む場合 → Dockerコンテナ
if cgroup.contains("/docker/") || cgroup.contains("docker-") {
    is_docker_container = true;
    
    // container IDを抽出
    // "/docker/abc123def456" → "abc123def456"
    // "docker-abc123def456.scope" → "abc123def456"
    docker_container_id = extract_container_id(cgroup);
}
```

#### container ID抽出
- cgroupfs driver: `/docker/<64文字>` → `<64文字>`
- systemd driver: `docker-<64文字>.scope` → `<64文字>`

---

### A.4 Podmanコンテナ検出

#### 判定条件
```rust
// cgroupパスに "libpod_parent" または "libpod-" を含む場合 → Podmanコンテナ
if cgroup.contains("libpod_parent") || cgroup.contains("libpod-") {
    is_podman_container = true;
    
    // container IDを抽出
    // "libpod_parent/container_12345" → "12345"
    // "libpod_12345.scope" → "12345"
    podman_container_id = extract_podman_id(cgroup);
}
```

#### container ID抽出
- rootless Podman: `/libpod_parent/container_<id>` → `<id>`
- systemd管理: `libpod_<id>.scope` → `<id>`

---

### A.5 Cronプロセス検出

#### 検出方法
`/proc/<pid>/comm` または `/proc/<pid>/cmdline` を解析

#### プロセス名パターン
| プロセス名 | 説明 | OS |
|-----------|------|-----|
| `cron` | Vixie Cron | Debian/Ubuntu |
| `crond` | ISC Cron | Red Hat/CentOS/Fedora |
| `anacron` | 代替cron | 各種ディストリビューション |
| `systemd-cron` | systemd実装 | systemd環境 |

#### 判定条件
```rust
// /proc/<pid>/comm でプロセス名をチェック
let comm = read_to_string(format!("/proc/{}/comm", pid))?;
match comm.trim() {
    "cron" | "crond" | "anacron" | "systemd-cron" => {
        is_cron_job = true;
    }
    _ => {}
}
```

#### 注意点
- cronジョブが再実行されるかどうかは、設定に依存する
- 定期実行ジョブ：次回スケジュールで再実行
- 一度きりのジョブ：再実行されない

---

### A.6 検出優先順位

複数の管理元が該当する場合の優先順位（表示順）:
1. systemd（最優先）
2. docker
3. podman
4. cron

※通常は1つのみ該当（systemd+dockerの場合は稀）

---

## まとめ

**主要機能**:
1. ✅ ポート番号 → アプリ名検索（`--port` / `-p`）
2. ✅ アプリ名 → ポート番号検索（引数なしで部分一致）
3. ✅ ポート一覧表示（`--list` / `-l`）
4. ✅ プロセスキル機能（`--kill`）
5. ✅ プロセス管理元の検出と警告（systemd/docker/podman/cron）
6. ✅ ヘルプ表示（`--help` / `-h`）

**表示情報**:
- ポート番号、PID、プロセス名、完全コマンド、ユーザー名、**MANAGER（必須）**

**管理元の種類**:
- **systemd**: サービスとして管理
- **docker**: Dockerコンテナ内で実行
- **podman**: Podmanコンテナ内で実行
- **cron**: cronジョブとして実行
- **-**: 通常プロセス（管理なし）

**環境**:
- Linux専用
- テーブル形式出力
- 管理元プロセスは検索結果で一目で分かるようにする
