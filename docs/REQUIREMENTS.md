# portfind 要件定義書

| バージョン | 日付 | 作成者 | ステータス |
|-----------|------|--------|----------|
| 1.1 | 2026-01-21 | - | ドラフト（修正版） |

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
+-------+------+----------+---------------------------------+--------------+----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | SYSTEMD  |
+-------+------+----------+---------------------------------+--------------+----------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | No       |
+-------+------+----------+---------------------------------+--------------+----------+
```

**要件**:
- ポート番号が見つからない場合: "指定されたポート8080は使用されていません" と表示して終了コード1
- TCP/UDP両方を検索対象にする
- **SYSTEMD列**でsystemd管理下かどうかを表示（Yes/No）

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
+----------+------+-------+---------------------------------+--------------+----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER         | SYSTEMD  |
+----------+------+-------+---------------------------------+--------------+----------+
| node     | 12345| 8080  | /usr/bin/node server.js        | tane         | No       |
| node     | 12346| 3000  | /usr/bin/node next dev         | tane         | No       |
| nginx    | 789  | 80    | nginx: master process           | root         | Yes      |
+----------+------+-------+---------------------------------+--------------+----------+
```

**要件**:
- **部分一致検索**（"node" で "nodemon" もヒット）
- アプリ名が見つからない場合: "指定されたアプリ名のプロセスが見つかりません" と表示して終了コード1
- **SYSTEMD列**でsystemd管理下かどうかを表示（Yes/No）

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

---

#### ⚠️ 2.2.2 systemd管理プロセスの警告（B案）

**機能説明**: プロセスがsystemdによって管理されている場合、**警告を表示して推奨コマンドを案内する**。

**検出と表示**:
- 検索結果のSYSTEMD列で即座に分かるように表示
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
- 検索結果でsystemd管理かどうかが一目で分かるようにする（SYSTEMD列）

---

### 2.3 ヘルプ表示

#### ❓ 2.3.1 --help / -h

**表示内容**:
```
portfind - ポート番号とアプリ名を双方向検索するCLIツール

使用法:
    portfind [OPTIONS] [APP_NAME]

検索モード:
    portfind --port <PORT>    ポート番号を指定してプロセスを検索
    portfind [APP_NAME]       アプリ名（部分一致）を指定して検索

オプション:
    -p, --port <PORT>          ポート番号を指定
    -k, --kill                 検索結果のプロセスを終了
    -h, --help                 このヘルプメッセージを表示
    -V, --version              バージョン情報を表示

例:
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
| SYSTEMD | systemd管理下かどうか | Yes, No |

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
- **systemd管理プロセスは検索結果で一目で分かるようにする**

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
    pub is_systemd_managed: bool,  // systemd管理下かどうか
    pub systemd_service: Option<String>,  // systemdサービス名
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
| `/proc/<pid>/cgroup` | systemd管理判定 |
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
+-------+------+----------+---------------------------------+--------------+----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | SYSTEMD  |
+-------+------+----------+---------------------------------+--------------+----------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane         | No       |
+-------+------+----------+---------------------------------+--------------+----------+
```

### 📝 5.2 アプリ名検索（systemd管理プロセスを含む）
```bash
$ portfind node
+----------+------+-------+---------------------------------+--------------+----------+
| PROCESS  | PID  | PORT  | COMMAND                         | USER         | SYSTEMD  |
+----------+------+-------+---------------------------------+--------------+----------+
| node     | 12345| 8080  | /usr/bin/node server.js        | tane         | No       |
| node     | 12346| 3000  | /usr/bin/node next dev         | tane         | No       |
+----------+------+-------+---------------------------------+--------------+----------+

$ portfind nginx
+----------+------+-------+----------------------------------+----------+----------+
| PROCESS  | PID  | PORT  | COMMAND                          | USER     | SYSTEMD  |
+----------+------+-------+----------------------------------+----------+----------+
| nginx    | 789  | 80    | nginx: master process           | root     | Yes      |
| nginx    | 790  | -     | nginx: worker process           | www-data | Yes      |
+----------+------+-------+----------------------------------+----------+----------+
```

### 📝 5.3 プロセスキル（通常プロセス）
```bash
$ portfind -p 3000 --kill
+-------+------+----------+---------------------------------+--------------+----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER         | SYSTEMD  |
+-------+------+----------+---------------------------------+--------------+----------+
| 3000  | 12346| node     | /usr/bin/node next dev         | tane         | No       |
+-------+------+----------+---------------------------------+--------------+----------+

プロセス 12346 (node) を終了します。よろしいですか？ (y/N): y
✓ プロセス 12346 を正常に終了しました
```

### 📝 5.4 プロセスキル（systemd管理）
```bash
$ portfind nginx --kill
+----------+------+-------+----------------------------------+----------+----------+
| PROCESS  | PID  | PORT  | COMMAND                          | USER     | SYSTEMD  |
+----------+------+-------+----------------------------------+----------+----------+
| nginx    | 789  | 80    | nginx: master process           | root     | Yes      |
| nginx    | 790  | -     | nginx: worker process           | www-data | Yes      |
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

---

## 6. 実装計画

### Phase 1: 基本検索機能（MVP）🎯
- [ ] CLI引数パース（clap設定）
- [ ] ポート→プロセス検索
- [ ] アプリ名→プロセス検索
- [ ] テーブル表示（SYSTEMD列を含む）

### Phase 2: プロセス情報収集 🔧
- [ ] `/proc` からのプロセス情報取得
- [ ] `ss` コマンドによるポートマッピング
- [ ] ユーザー名取得
- [ ] systemd管理判定（/proc/<pid>/cgroup）

### Phase 3: プロセスキル機能 ⚡
- [ ] `--kill` フラグ実装
- [ ] 確認プロンプト
- [ ] kill実行ロジック
- [ ] systemd管理プロセスの警告表示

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

---

## 8. リスクと対策

| リスク | 影響 | 対策 |
|--------|------|------|
| `ss` コマンドがインストールされていない | 機能不能 | エラーメッセージ表示 |
| root権限なしで他ユーザープロセスをkillしようとする | 失敗 | 適切な権限エラーを表示 |
| systemdのバージョン差異 | 検出不能 | 複数の方法を試行（cgroup、systemctl） |
| 大量プロセス環境での性能低下 | 使用感悪化 | 並列処理を検討 |

---

## 変更履歴

| バージョン | 日付 | 変更内容 |
|-----------|------|----------|
| 1.0 | 2026-01-21 | 初版作成 |
| 1.1 | 2026-01-21 | アプリ名をportfindに変更、SYSTEMD列を必須項目に追加、systemd警告をB案に変更 |

---

## 付録A: systemd検出ロジック詳細

### A.1 /proc/<pid>/cgroup 解析

```
# 例1: systemd管理プロセス
0::/system.slice/nginx.service  → systemd_service = "nginx.service", is_systemd_managed = true

# 例2: ユーザーセッション
0::/user.slice/user-1000.slice/session-1.scope  → is_systemd_managed = false

# 例3: ドッカーコンテナ
0::/docker/abc123  → is_systemd_managed = false
```

### A.2 systemd管理判定条件

```rust
// cgroupパスに "system.slice/" が含まれる場合 → systemd管理
// "user.slice/" や "docker/" はsystemd管理とはみなさない
if cgroup.contains("/system.slice/") {
    // サービス名を抽出: "system.slice/nginx.service" → "nginx.service"
    is_systemd_managed = true;
}
```

---

## まとめ

**主要機能**:
1. ✅ ポート番号 → アプリ名検索（`--port` / `-p`）
2. ✅ アプリ名 → ポート番号検索（引数なしで部分一致）
3. ✅ プロセスキル機能（`--kill`）
4. ✅ systemd管理プロセスの検出と警告（検索結果で表示、kill時に警告）
5. ✅ ヘルプ表示（`--help` / `-h`）

**表示情報**:
- ポート番号、PID、プロセス名、完全コマンド、ユーザー名、**SYSTEMD（必須）**

**環境**:
- Linux専用
- テーブル形式出力
- systemd管理プロセスは検索結果で一目で分かるようにする
