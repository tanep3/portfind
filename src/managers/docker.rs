use crate::managers::util::read_cgroup;
use crate::managers::{ManagerInfo, ProcessManager};

#[derive(Debug, Clone, Copy)]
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

    fn clone_box(&self) -> Box<dyn ProcessManager> {
        Box::new(*self)
    }
}

fn extract_container_id(cgroup_path: &str) -> Option<String> {
    if let Some(pos) = cgroup_path.rfind("/docker/") {
        let start = pos + "/docker/".len();
        if let Some(end) = cgroup_path[start..].find(|c| c == '/' || c == '\n') {
            return Some(cgroup_path[start..start + end].to_string());
        } else {
            return Some(cgroup_path[start..].trim().to_string());
        }
    } else if let Some(pos) = cgroup_path.rfind("docker-") {
        let start = pos + "docker-".len();
        if let Some(end) = cgroup_path[start..].find(".scope") {
            return Some(cgroup_path[start..start + end].to_string());
        }
    }
    None
}
