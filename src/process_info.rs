use crate::error::PortfindError;
use crate::managers::ProcessManager;
use std::fs;

pub struct ProcessInfo {
    pub pid: u32,
    pub user: String,
    pub process_name: String,
    pub command: String,
    pub ports: Vec<PortInfo>,
    pub managers: Vec<Box<dyn ProcessManager>>,
}

impl Clone for ProcessInfo {
    fn clone(&self) -> Self {
        Self {
            pid: self.pid,
            user: self.user.clone(),
            process_name: self.process_name.clone(),
            command: self.command.clone(),
            ports: self.ports.clone(),
            managers: self.managers.iter().map(|m| m.clone_box()).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub protocol: String,
    pub state: String,
}

impl ProcessInfo {
    pub fn new(pid: u32) -> Result<Self, PortfindError> {
        let user = get_user_name(pid)?;
        let process_name = get_process_name(pid)?;
        let command = get_command_line(pid)?;
        let ports = Vec::new();
        let managers = Vec::new();

        Ok(Self {
            pid,
            user,
            process_name,
            command,
            ports,
            managers,
        })
    }

    pub fn manager_display(&self) -> String {
        let manager_names: Vec<String> =
            self.managers.iter().map(|m| m.name().to_string()).collect();

        if manager_names.is_empty() {
            "-".to_string()
        } else {
            manager_names.join("+")
        }
    }

    pub fn get_warning(&self) -> Option<String> {
        for manager in &self.managers {
            if let Some(info) = manager.get_info(self.pid) {
                return Some(manager.get_warning(self.pid, &info));
            }
        }
        None
    }
}

fn get_user_name(pid: u32) -> Result<String, PortfindError> {
    let uid = get_uid(pid)?;
    let users = read_passwd()?;

    for line in users.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 && parts[2] == uid.to_string() {
            return Ok(parts[0].to_string());
        }
    }

    Ok(uid.to_string())
}

fn get_uid(pid: u32) -> Result<u32, PortfindError> {
    let path = format!("/proc/{}/status", pid);
    let status = fs::read_to_string(&path)
        .map_err(|e| PortfindError::ProcessInfoError(format!("Failed to read status: {}", e)))?;

    for line in status.lines() {
        if line.starts_with("Uid:") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                return parts[1].parse::<u32>().map_err(|e| {
                    PortfindError::ProcessInfoError(format!("Failed to parse UID: {}", e))
                });
            }
        }
    }

    Err(PortfindError::ProcessInfoError("UID not found".to_string()))
}

fn get_process_name(pid: u32) -> Result<String, PortfindError> {
    let path = format!("/proc/{}/comm", pid);
    let comm = fs::read_to_string(&path)
        .map_err(|e| PortfindError::ProcessInfoError(format!("Failed to read comm: {}", e)))?;
    Ok(comm.trim().to_string())
}

fn get_command_line(pid: u32) -> Result<String, PortfindError> {
    let path = format!("/proc/{}/cmdline", pid);
    let cmdline = fs::read_to_string(&path)
        .map_err(|e| PortfindError::ProcessInfoError(format!("Failed to read cmdline: {}", e)))?;

    let filtered = cmdline.bytes().filter(|&b| b != 0).collect::<Vec<_>>();
    let command = String::from_utf8_lossy(&filtered)
        .replace(' ', " ")
        .trim()
        .to_string();

    if command.is_empty() {
        get_process_name(pid)
    } else {
        Ok(command)
    }
}

fn read_passwd() -> Result<String, PortfindError> {
    fs::read_to_string("/etc/passwd")
        .map_err(|e| PortfindError::ProcessInfoError(format!("Failed to read passwd: {}", e)))
}
