# portfind システム設計書

| バージョン | 日付 | 作成者 | ステータス |
|-----------|------|--------|----------|
| 1.0 | 2026-01-21 | - | ドラフト |

---

## 1. 設計の目標

### 1.1 基本方針
- **拡張性**: 新しい管理元（Kubernetes等）を追加しやすい
- **保守性**: 各管理元の検出ロジックを独立させる
- **テスト可能性**: 各コンポーネントを単体テスト可能にする
- **パフォーマンス**: 1000プロセス以上の環境でも500ms以内で動作

### 1.2 重要な設計判断
- **Traitによる抽象化**: 管理元検出を `ProcessManager` traitで抽象化
- **Strategy Pattern**: 各管理元を独立したstrategyとして実装
- **Chain of Responsibility**: 複数の管理元を順次判定
- **Error Handling**: `thiserror`で明確なエラー型定義

---

## 2. アーキテクチャ

### 2.1 全体図

```
┌─────────────────────────────────────────────────────────────┐
│                         CLI Layer                         │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐              │
│  │ main.rs  │  │  cli.rs   │  │ error.rs │              │
│  └────┬─────┘  └────┬─────┘  └──────────┘              │
│       │             │                                      │
└───────┼─────────────┼──────────────────────────────────────┘
        │             │
        ▼             ▼
┌─────────────────────────────────────────────────────────────┐
│                      Core Layer                            │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐              │
│  │search.rs  │  │process   │  │ killer.  │              │
│  │          │  │_info.rs  │  │   rs     │              │
│  └────┬─────┘  └────┬─────┘  └──────────┘              │
│       │             │                                      │
└───────┼─────────────┼──────────────────────────────────────┘
        │             │
        ▼             ▼
┌─────────────────────────────────────────────────────────────┐
│               Process Manager Layer                        │
│  ┌────────────────────────────────────────────────────┐   │
│  │              ProcessManager trait                  │   │
│  │  - detect(pid: u32) -> bool                      │   │
│  │  - get_info(pid: u32) -> Option<ManagerInfo>      │   │
│  │  - get_warning(pid: u32, info: &ManagerInfo) ->   │   │
│  │    String                                          │   │
│  └────────────────────────────────────────────────────┘   │
│       │                                                    │
│       ├───────────┬───────────┬───────────┬─────────────┤   │
│       ▼           ▼           ▼           ▼             │   │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐      │   │
│  │ Systemd │ │ Docker  │ │ Podman  │ │  Cron   │      │   │
│  │ Manager │ │ Manager │ │ Manager │ │ Manager │      │   │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘      │   │
└─────────────────────────────────────────────────────────────┘
        │
        ▼
┌─────────────────────────────────────────────────────────────┐
│                  Output Layer                             │
│  ┌──────────┐                                             │
│  │output.rs │                                             │
│  └──────────┘                                             │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 モジュール一覧

| モジュール | 責務 | 依存 |
|-----------|------|------|
| `main.rs` | アプリケーションエントリーポイント、CLI引数のルーティング | cli, search, killer, output |
| `cli.rs` | コマンドライン引数の定義とパース（clap） | - |
| `search.rs` | 検索ロジック（ポート→プロセス、アプリ名→プロセス、ポート一覧） | process_info, managers |
| `process_info.rs` | プロセス情報の収集（/proc, ssコマンド） | managers |
| `killer.rs` | プロセスキル機能、警告表示 | process_info, managers |
| `output.rs` | テーブル形式の出力 | process_info |
| `error.rs` | エラー型の定義（thiserror） | - |
| `managers/mod.rs` | 管理元検出のトレイト定義 | - |
| `managers/systemd.rs` | systemd管理プロセスの検出 | managers/mod.rs |
| `managers/docker.rs` | Dockerコンテナプロセスの検出 | managers/mod.rs |
| `managers/podman.rs` | Podmanコンテナプロセスの検出 | managers/mod.rs |
| `managers/cron.rs` | cronジョブプロセスの検出 | managers/mod.rs |

---

## 3. データ構造

### 3.1 コアデータ構造

```rust
// process_info.rs

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub user: String,
    pub process_name: String,
    pub command: String,
    pub ports: Vec<PortInfo>,
    pub managers: Vec<Box<dyn ProcessManager>>,
}

#[derive(Debug, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub protocol: String, // "TCP" or "UDP"
    pub state: String,    // "LISTEN", "ESTABLISHED", etc.
}

impl ProcessInfo {
    pub fn manager_display(&self) -> String {
        let manager_names: Vec<String> = self.managers
            .iter()
            .map(|m| m.name().to_string())
            .collect();
        
        if manager_names.is_empty() {
            "-".to_string()
        } else {
            manager_names.join("+")
        }
    }
    
    pub fn get_warning(&self) -> Option<String> {
        // 優先順位順: systemd > docker > podman > cron
        for manager in &self.managers {
            if let Some(info) = manager.get_info(self.pid) {
                return Some(manager.get_warning(self.pid, &info));
            }
        }
        None
    }
}
```

### 3.2 管理元情報

```rust
// managers/mod.rs

#[derive(Debug, Clone)]
pub struct ManagerInfo {
    pub id: Option<String>,  // service名, container ID等
    pub name: String,        // manager名（systemd, docker, etc.）
}

pub trait ProcessManager: Send + Sync {
    /// マネージャー名を返す
    fn name(&self) -> &str;
    
    /// 指定PIDがこのマネージャーで管理されているか検出
    fn detect(&self, pid: u32) -> bool;
    
    /// マネージャー情報を取得
    fn get_info(&self, pid: u32) -> Option<ManagerInfo>;
    
    /// kill時の警告メッセージを生成
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String;
}

// マネージャーの優先順位を定義
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ManagerPriority {
    Systemd = 0,
    Docker = 1,
    Podman = 2,
    Cron = 3,
}
```

### 3.3 各マネージャーの実装

```rust
// managers/systemd.rs

pub struct SystemdManager;

impl ProcessManager for SystemdManager {
    fn name(&self) -> &str {
        "systemd"
    }
    
    fn detect(&self, pid: u32) -> bool {
        self.get_info(pid).is_some()
    }
    
    fn get_info(&self, pid: u32) -> Option<ManagerInfo> {
        let cgroup_path = read_cgroup(pid)?;
        
        // cgroup v2
        if cgroup_path.contains("/system.slice/") 
            && !cgroup_path.contains("docker-") 
            && !cgroup_path.contains("libpod_parent") {
            
            // サービス名を抽出
            if let Some(service_name) = extract_service_name(&cgroup_path) {
                return Some(ManagerInfo {
                    id: Some(service_name),
                    name: "systemd".to_string(),
                });
            }
        }
        
        None
    }
    
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String {
        let service_name = info.id.as_deref().unwrap_or("unknown");
        format!(
            "⚠️  警告: プロセス{} ({}) は systemd によって管理されています\n\
             \n\
                 このプロセスを直接killすると、systemdが自動的に再起動します。\n\
             \n\
                 推奨コマンド:\n\
                   sudo systemctl stop {}      # サービス停止\n\
                   sudo systemctl disable {}   # 自動起動無効化\n\
                   sudo systemctl status {}    # ステータス確認\n\
             \n\
                 それでも直接killしますか？ (y/N):",
            pid, service_name, service_name, service_name, service_name
        )
    }
}
```

```rust
// managers/docker.rs

pub struct DockerManager;

impl ProcessManager for DockerManager {
    fn name(&self) -> &str {
        "docker"
    }
    
    fn detect(&self, pid: u32) -> bool {
        self.get_info(pid).is_some()
    }
    
    fn get_info(&self, pid: u32) -> Option<ManagerInfo> {
        let cgroup_path = read_cgroup(pid)?;
        
        // cgroupパスに "/docker/" または "docker-" を含む
        if cgroup_path.contains("/docker/") || cgroup_path.contains("docker-") {
            if let Some(container_id) = extract_container_id(&cgroup_path) {
                return Some(ManagerInfo {
                    id: Some(container_id),
                    name: "docker".to_string(),
                });
            }
        }
        
        None
    }
    
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String {
        let container_id = info.id.as_deref().unwrap_or("unknown");
        format!(
            "⚠️  警告: プロセス{} ({}) は Docker コンテナ内で動作しています\n\
             \n\
                 このプロセスを直接killすると、Dockerが自動的に再起動する可能性があります。\n\
             \n\
                 推奨コマンド:\n\
                   docker stop {}           # コンテナ停止\n\
                   docker rm {}             # コンテナ削除\n\
                   docker ps -a             # コンテナ一覧\n\
                   docker logs {}           # ログ確認\n\
             \n\
                 それでも直接killしますか？ (y/N):",
            pid, container_id, container_id, container_id, container_id
        )
    }
}
```

```rust
// managers/podman.rs

pub struct PodmanManager;

impl ProcessManager for PodmanManager {
    fn name(&self) -> &str {
        "podman"
    }
    
    fn detect(&self, pid: u32) -> bool {
        self.get_info(pid).is_some()
    }
    
    fn get_info(&self, pid: u32) -> Option<ManagerInfo> {
        let cgroup_path = read_cgroup(pid)?;
        
        // cgroupパスに "libpod_parent" または "libpod-" を含む
        if cgroup_path.contains("libpod_parent") || cgroup_path.contains("libpod-") {
            if let Some(container_id) = extract_podman_id(&cgroup_path) {
                return Some(ManagerInfo {
                    id: Some(container_id),
                    name: "podman".to_string(),
                });
            }
        }
        
        None
    }
    
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String {
        let container_id = info.id.as_deref().unwrap_or("unknown");
        format!(
            "⚠️  警告: プロセス{} ({}) は Podman コンテナ内で動作しています\n\
             \n\
                 このプロセスを直接killすると、Podmanが自動的に再起動する可能性があります。\n\
             \n\
                 推奨コマンド:\n\
                   podman stop {}           # コンテナ停止\n\
                   podman rm {}             # コンテナ削除\n\
                   podman ps -a             # コンテナ一覧\n\
                   podman logs {}           # ログ確認\n\
             \n\
                 それでも直接killしますか？ (y/N):",
            pid, container_id, container_id, container_id, container_id
        )
    }
}
```

```rust
// managers/cron.rs

pub struct CronManager;

impl ProcessManager for CronManager {
    fn name(&self) -> &str {
        "cron"
    }
    
    fn detect(&self, pid: u32) -> bool {
        self.get_info(pid).is_some()
    }
    
    fn get_info(&self, pid: u32) -> Option<ManagerInfo> {
        let comm = read_to_string(format!("/proc/{}/comm", pid)).ok()?;
        let comm = comm.trim();
        
        match comm {
            "cron" | "crond" | "anacron" | "systemd-cron" => {
                Some(ManagerInfo {
                    id: Some(comm.to_string()),
                    name: "cron".to_string(),
                })
            }
            _ => None,
        }
    }
    
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String {
        let process_type = info.id.as_deref().unwrap_or("cron");
        format!(
            "⚠️  注意: プロセス{} ({}) は cron ジョブの可能性があります\n\
             \n\
                 このプロセスをkillしても、次回のスケジュールで再実行される可能性があります。\n\
             \n\
                 確認方法:\n\
                   crontab -l                      # cronジョブ一覧\n\
                   cat /var/log/cron.log           # cronログ\n\
             \n\
                 現在のプロセスを終了しますか？ (y/N):",
            pid, process_type
        )
    }
}
```

---

## 4. CLI引数定義

### 4.1 clapによる定義

```rust
// cli.rs

use clap::{Parser, ValueEnum};

#[derive(Parser, Debug, Clone)]
#[command(name = "portfind")]
#[command(about = "ポート番号とアプリ名を双方向検索するCLIツール", long_about = None)]
pub struct Args {
    /// 使用中のポートを一覧表示
    #[arg(short = 'l', long = "list", conflicts_with = "kill")]
    pub list: bool,
    
    /// ポート番号を指定してプロセスを検索
    #[arg(short = 'p', long = "port", value_name = "PORT")]
    pub port: Option<u16>,
    
    /// 検索結果のプロセスを終了
    #[arg(short = 'k', long = "kill", conflicts_with = "list")]
    pub kill: bool,
    
    /// アプリ名（部分一致）を指定して検索
    #[arg(value_name = "APP_NAME")]
    pub app_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    List,
    Port,
    AppName,
}

impl Args {
    pub fn search_mode(&self) -> SearchMode {
        if self.list {
            SearchMode::List
        } else if self.port.is_some() {
            SearchMode::Port
        } else {
            SearchMode::AppName
        }
    }
}
```

---

## 5. 検索ロジック

### 5.1 search.rsの構造

```rust
// search.rs

use crate::cli::{Args, SearchMode};
use crate::process_info::ProcessInfo;
use crate::managers::{ProcessManager, SystemdManager, DockerManager, PodmanManager, CronManager};

pub struct SearchEngine {
    managers: Vec<Box<dyn ProcessManager>>,
}

impl SearchEngine {
    pub fn new() -> Self {
        // 優先順位順にマネージャーを登録
        Self {
            managers: vec![
                Box::new(SystemdManager),
                Box::new(DockerManager),
                Box::new(PodmanManager),
                Box::new(CronManager),
            ],
        }
    }
    
    /// 全プロセスの検出（--list用）
    pub fn list_all(&self) -> Result<Vec<ProcessInfo>> {
        let processes = collect_all_processes()?;
        
        // 各プロセスの管理元を判定
        let mut processes_with_managers = vec![];
        for mut process in processes {
            self.detect_managers(&mut process);
            processes_with_managers.push(process);
        }
        
        Ok(processes_with_managers)
    }
    
    /// ポート番号で検索
    pub fn search_by_port(&self, port: u16) -> Result<Option<ProcessInfo>> {
        let port_processes = self.list_all()?
            .into_iter()
            .filter(|p| p.ports.iter().any(|info| info.port == port))
            .collect::<Vec<_>>();
        
        if port_processes.is_empty() {
            Ok(None)
        } else {
            Ok(Some(port_processes.into_iter().next().unwrap()))
        }
    }
    
    /// アプリ名で検索（部分一致）
    pub fn search_by_app_name(&self, app_name: &str) -> Result<Vec<ProcessInfo>> {
        let processes = self.list_all()?
            .into_iter()
            .filter(|p| p.process_name.contains(app_name))
            .collect();
        
        if processes.is_empty() {
            Ok(vec![])
        } else {
            Ok(processes)
        }
    }
    
    /// 各プロセスの管理元を検出
    fn detect_managers(&self, process: &mut ProcessInfo) {
        for manager in &self.managers {
            if manager.detect(process.pid) {
                process.managers.push(manager.clone_box());
            }
        }
    }
}

// ProcessManager traitにclone_boxメソッドを追加（必要に応じて）
trait CloneableProcessManager: ProcessManager {
    fn clone_box(&self) -> Box<dyn ProcessManager>;
}

impl<T: ProcessManager + Clone + 'static> CloneableProcessManager for T {
    fn clone_box(&self) -> Box<dyn ProcessManager> {
        Box::new(self.clone())
    }
}
```

---

## 6. プロセスキル機能

### 6.1 killer.rsの構造

```rust
// killer.rs

use crate::process_info::ProcessInfo;
use std::io::{self, Write};

pub struct ProcessKiller;

impl ProcessKiller {
    pub fn kill_process(process: &ProcessInfo) -> Result<()> {
        // 警告を表示
        if let Some(warning) = process.get_warning() {
            println!("{}", warning);
            
            // ユーザー確認
            print!("> ");
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            
            if !input.trim().to_lowercase().starts_with('y') {
                println!("終了をキャンセルしました");
                return Err(KillError::Cancelled);
            }
        } else {
            // 通常の確認プロンプト
            println!(
                "プロセス {} ({}) を終了します。よろしいですか？ (y/N):",
                process.pid, process.process_name
            );
            print!("> ");
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            
            if !input.trim().to_lowercase().starts_with('y') {
                println!("終了をキャンセルしました");
                return Err(KillError::Cancelled);
            }
        }
        
        // kill実行
        nix::unistd::kill(process.pid, nix::sys::signal::Signal::SIGTERM)?;
        println!("✓ プロセス {} を正常に終了しました", process.pid);
        
        Ok(())
    }
    
    pub fn kill_multiple(processes: &[ProcessInfo]) -> Result<()> {
        println!("どのプロセスを終了しますか？ (PIDを入力、複数指定はカンマ区切り):");
        for p in processes {
            println!("  {} ({})", p.pid, p.process_name);
        }
        
        print!("> ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        
        let pids: Vec<u32> = input
            .trim()
            .split(',')
            .filter_map(|s| s.trim().parse::<u32>().ok())
            .collect();
        
        if pids.is_empty() {
            return Err(KillError::InvalidPidInput);
        }
        
        for pid in pids {
            if let Some(process) = processes.iter().find(|p| p.pid == pid) {
                Self::kill_process(process)?;
            } else {
                eprintln!("警告: PID {} のプロセスが見つかりません", pid);
            }
        }
        
        Ok(())
    }
}
```

---

## 7. エラーハンドリング

### 7.1 エラー型の定義

```rust
// error.rs

use thiserror::Error;

#[derive(Error, Debug)]
pub enum PortfindError {
    #[error("ポート {0} は使用されていません")]
    PortNotFound(u16),
    
    #[error("アプリ名 '{0}' のプロセスが見つかりません")]
    AppNameNotFound(String),
    
    #[error("使用中のポートはありません")]
    NoPortsInUse,
    
    #[error("--list と --kill は同時に使用できません")]
    ListAndKillConflict,
    
    #[error("コマンド実行エラー: {0}")]
    CommandError(#[from] std::io::Error),
    
    #[error("プロセス情報の取得に失敗しました: {0}")]
    ProcessInfoError(String),
    
    #[error("killエラー: {0}")]
    KillError(#[from] KillError),
}

#[derive(Error, Debug)]
pub enum KillError {
    #[error("終了をキャンセルしました")]
    Cancelled,
    
    #[error("無効なPIDが入力されました")]
    InvalidPidInput,
    
    #[error("プロセスの終了に失敗しました: {0}")]
    KillFailed(String),
    
    #[error("権限がありません")]
    PermissionDenied,
}
```

---

## 8. 出力表示

### 8.1 tabledによるテーブル表示

```rust
// output.rs

use crate::process_info::ProcessInfo;
use tabled::{Table, Tabled};

#[derive(Tabled)]
struct ProcessRow {
    #[tabled(rename = "PORT")]
    port: String,
    
    #[tabled(rename = "PID")]
    pid: u32,
    
    #[tabled(rename = "PROCESS")]
    process: String,
    
    #[tabled(rename = "COMMAND")]
    command: String,
    
    #[tabled(rename = "USER")]
    user: String,
    
    #[tabled(rename = "MANAGER")]
    manager: String,
}

pub fn print_processes(processes: &[ProcessInfo]) {
    let rows: Vec<ProcessRow> = processes
        .iter()
        .map(|p| {
            let port_str = if p.ports.is_empty() {
                "-".to_string()
            } else {
                p.ports[0].port.to_string()
            };
            
            ProcessRow {
                port: port_str,
                pid: p.pid,
                process: p.process_name.clone(),
                command: p.command.chars().take(50).collect::<String>(), // 長すぎる場合カット
                user: p.user.clone(),
                manager: p.manager_display(),
            }
        })
        .collect();
    
    let table = Table::new(rows).to_string();
    println!("{}", table);
}
```

---

## 9. テスト戦略

### 9.1 単体テスト

| モジュール | テスト項目 |
|-----------|-----------|
| `managers/systemd.rs` | cgroupパスからの正しい検出、サービス名抽出 |
| `managers/docker.rs` | cgroupパスからの正しい検出、container ID抽出 |
| `managers/podman.rs` | cgroupパスからの正しい検出、container ID抽出 |
| `managers/cron.rs` | プロセス名からの正しい検出 |
| `search.rs` | 各検索モードの動作 |
| `killer.rs` | 確認プロンプト、killロジック |

### 9.2 統合テスト

```rust
// tests/integration_test.rs

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_port_search() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--port", "22"])
        .assert()
        .success();
}

#[test]
fn test_list_ports() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--list"])
        .assert()
        .success();
}

#[test]
fn test_app_name_search() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["sshd"])
        .assert()
        .success();
}
```

---

## 10. 実装の優先順位

### Phase 1: 基盤構築
1. プロジェクト設定（Cargo.toml）
2. エラー型定義（error.rs）
3. CLI引数定義（cli.rs）
4. ProcessManagerトレイト定義（managers/mod.rs）

### Phase 2: プロセス情報収集
5. /proc情報収集（process_info.rs）
6. ssコマンドによるポートマッピング
7. 各マネージャー実装（systemd, docker, podman, cron）

### Phase 3: 検索ロジック
8. SearchEngine実装（search.rs）
9. ポート検索
10. アプリ名検索
11. ポート一覧表示（--list）

### Phase 4: プロセスキル
12. ProcessKiller実装（killer.rs）
13. killロジック
14. 警告表示

### Phase 5: 出力表示
15. テーブル表示（output.rs）

### Phase 6: メイン処理
16. main.rs実装
17. エラーハンドリング統合

### Phase 7: テスト
18. 単体テスト
19. 統合テスト

---

## まとめ

このシステム設計により、以下の目標を達成できます：

1. **拡張性**: 新しい管理元を追加する場合、`ProcessManager` traitを実装するだけで済む
2. **保守性**: 各管理元の検出ロジックが独立しているため、変更の影響範囲が限定される
3. **テスト可能性**: 各コンポーネントを単体テスト可能
4. **パフォーマンス**: 必要な情報のみを収集し、無駄な処理を回避

特に **ProcessManager traitによる抽象化** がこの設計の核であり、ユーザーから指示された「traitをうまく作って抽象化してコーディングしてね」という要件を満たしています。
