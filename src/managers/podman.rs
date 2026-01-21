use crate::managers::util::read_cgroup;
use crate::managers::{ManagerInfo, ProcessManager};

#[derive(Debug, Clone, Copy)]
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

    fn clone_box(&self) -> Box<dyn ProcessManager> {
        Box::new(*self)
    }
}

fn extract_podman_id(cgroup_path: &str) -> Option<String> {
    if let Some(pos) = cgroup_path.rfind("libpod_parent/container_") {
        let start = pos + "libpod_parent/container_".len();
        if let Some(end) = cgroup_path[start..].find(|c| c == '/' || c == '\n') {
            return Some(cgroup_path[start..start + end].to_string());
        } else {
            return Some(cgroup_path[start..].trim().to_string());
        }
    } else if let Some(pos) = cgroup_path.rfind("libpod_") {
        let start = pos + "libpod_".len();
        if let Some(end) = cgroup_path[start..].find(".scope") {
            return Some(cgroup_path[start..start + end].to_string());
        }
    }
    None
}
