mod cron;
mod docker;
mod podman;
mod systemd;
mod util;

use std::fmt;

pub use cron::CronManager;
pub use docker::DockerManager;
pub use podman::PodmanManager;
pub use systemd::SystemdManager;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ManagerPriority {
    Systemd = 0,
    Docker = 1,
    Podman = 2,
    Cron = 3,
}

#[derive(Debug, Clone)]
pub struct ManagerInfo {
    pub id: Option<String>,
    pub name: String,
}

pub trait ProcessManager: Send + Sync {
    fn name(&self) -> &str;
    fn detect(&self, pid: u32) -> bool;
    fn get_info(&self, pid: u32) -> Option<ManagerInfo>;
    fn get_warning(&self, pid: u32, info: &ManagerInfo) -> String;
    fn clone_box(&self) -> Box<dyn ProcessManager>;
}

impl fmt::Debug for dyn ProcessManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProcessManager({})", self.name())
    }
}
