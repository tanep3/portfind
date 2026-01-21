use crate::managers::util::read_cgroup;
use crate::managers::{ManagerInfo, ProcessManager};

#[derive(Debug, Clone, Copy)]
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

        if (cgroup_path.contains("/system.slice/") || cgroup_path.contains("/user.slice/"))
            && (cgroup_path.contains(".service") || cgroup_path.contains(".scope"))
            && !cgroup_path.contains("docker-")
            && !cgroup_path.contains("libpod_parent")
        {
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

    fn clone_box(&self) -> Box<dyn ProcessManager> {
        Box::new(*self)
    }
}

fn extract_service_name(cgroup_path: &str) -> Option<String> {
    let base_path = if let Some(pos) = cgroup_path.rfind("/system.slice/") {
        &cgroup_path[pos + "/system.slice/".len()..]
    } else if let Some(pos) = cgroup_path.rfind("/user.slice/") {
        &cgroup_path[pos + "/user.slice/".len()..]
    } else {
        return None;
    };

    if let Some(end) = base_path.rfind(".scope") {
        return Some(base_path[..end].to_string());
    } else if let Some(end) = base_path.rfind(".service") {
        return Some(base_path[..end].to_string());
    }

    None
}
