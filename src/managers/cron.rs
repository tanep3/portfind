use crate::managers::{ManagerInfo, ProcessManager};
use std::fs;

#[derive(Debug, Clone, Copy)]
pub struct CronManager;

impl ProcessManager for CronManager {
    fn name(&self) -> &str {
        "cron"
    }

    fn detect(&self, pid: u32) -> bool {
        self.get_info(pid).is_some()
    }

    fn get_info(&self, pid: u32) -> Option<ManagerInfo> {
        let comm = read_comm(pid)?;
        let comm = comm.trim();

        match comm {
            "cron" | "crond" | "anacron" | "systemd-cron" => Some(ManagerInfo {
                id: Some(comm.to_string()),
                name: "cron".to_string(),
            }),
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

    fn clone_box(&self) -> Box<dyn ProcessManager> {
        Box::new(*self)
    }
}

fn read_comm(pid: u32) -> Option<String> {
    let path = format!("/proc/{}/comm", pid);
    fs::read_to_string(path).ok()
}
