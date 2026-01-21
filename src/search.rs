use crate::cli::SearchMode;
use crate::error::PortfindError;
use crate::managers::{CronManager, DockerManager, PodmanManager, ProcessManager, SystemdManager};
use crate::process_info::{PortInfo, ProcessInfo};
use regex::Regex;
use std::collections::HashMap;
use std::process::Command;

lazy_static::lazy_static! {
    static ref PID_REGEX: Regex = Regex::new(r"pid=(\d+)").unwrap();
    static ref ADDRESS_REGEX: Regex = Regex::new(r"[\d.:]+:(\d+)$").unwrap();
}

pub struct SearchEngine {
    managers: Vec<Box<dyn ProcessManager>>,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self {
            managers: vec![
                Box::new(SystemdManager),
                Box::new(DockerManager),
                Box::new(PodmanManager),
                Box::new(CronManager),
            ],
        }
    }

    pub fn execute(
        &self,
        mode: &SearchMode,
        args: &crate::cli::Args,
    ) -> Result<Vec<ProcessInfo>, PortfindError> {
        match mode {
            SearchMode::List => self.list_all(),
            SearchMode::Port => {
                if let Some(port) = args.port {
                    let result = self.search_by_port(port)?;
                    if result.is_none() {
                        Err(PortfindError::PortNotFound(port))
                    } else {
                        Ok(result.into_iter().collect())
                    }
                } else {
                    Err(PortfindError::PortNotFound(0))
                }
            }
            SearchMode::AppName => {
                if let Some(app_name) = &args.app_name {
                    let result = self.search_by_app_name(app_name)?;
                    if result.is_empty() {
                        Err(PortfindError::AppNameNotFound(app_name.clone()))
                    } else {
                        Ok(result)
                    }
                } else {
                    self.list_all()
                }
            }
        }
    }

    fn list_all(&self) -> Result<Vec<ProcessInfo>, PortfindError> {
        let port_info = self.get_port_info()?;

        if port_info.is_empty() {
            return Err(PortfindError::NoPortsInUse);
        }

        let mut processes = Vec::new();

        for (pid, port_infos) in port_info {
            if let Ok(mut process) = ProcessInfo::new(pid) {
                process.ports = port_infos;
                self.detect_managers(&mut process);
                processes.push(process);
            }
        }

        processes.sort_by_key(|p| {
            if p.ports.is_empty() {
                u16::MAX
            } else {
                p.ports[0].port
            }
        });

        Ok(processes)
    }

    fn search_by_port(&self, port: u16) -> Result<Option<ProcessInfo>, PortfindError> {
        let port_info = self.get_port_info()?;

        for (pid, port_infos) in port_info {
            if port_infos.iter().any(|info| info.port == port) {
                if let Ok(mut process) = ProcessInfo::new(pid) {
                    process.ports = port_infos;
                    self.detect_managers(&mut process);
                    return Ok(Some(process));
                }
            }
        }

        Ok(None)
    }

    fn search_by_app_name(&self, app_name: &str) -> Result<Vec<ProcessInfo>, PortfindError> {
        let port_info = self.get_port_info()?;
        let mut processes = Vec::new();

        for (pid, port_infos) in port_info {
            if let Ok(mut process) = ProcessInfo::new(pid) {
                process.ports = port_infos;
                self.detect_managers(&mut process);

                if process.process_name.contains(app_name) {
                    processes.push(process);
                }
            }
        }

        Ok(processes)
    }

    fn get_port_info(&self) -> Result<Vec<(u32, Vec<PortInfo>)>, PortfindError> {
        let output = Command::new("ss")
            .args(["-tulpn", "--numeric"])
            .output()
            .map_err(PortfindError::CommandError)?;

        let mut port_map = HashMap::new();

        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if line.is_empty() || line.starts_with("Netid") {
                continue;
            }

            if let Some((pid, port_info)) = self.parse_line(line) {
                port_map.entry(pid).or_insert_with(Vec::new).push(port_info);
            }
        }

        Ok(port_map.into_iter().collect())
    }

    /// Parse a line from `ss -tulpn --numeric` command output
    ///
    /// Expected format:
    /// Netid State  Recv-Q Send-Q  Local Address:Port   Peer Address:Port Process
    /// tcp   LISTEN 0      128     0.0.0.0:22          0.0.0.0:*        users:(("sshd",pid=788,fd=3))
    fn parse_line(&self, line: &str) -> Option<(u32, PortInfo)> {
        // Skip header line
        if line.starts_with("Netid") {
            return None;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 7 {
            return None;
        }

        // Extract protocol (column 0): "tcp", "tcp6", "udp", "udp6"
        let protocol = if parts[0].starts_with("tcp") {
            "TCP"
        } else if parts[0].starts_with("udp") {
            "UDP"
        } else {
            return None;
        };

        // Extract state (column 1): "LISTEN", "ESTAB", "UNCONN", etc.
        let state = parts[1];

        // Extract local address (column 4): "0.0.0.0:22", "[::]:22", etc.
        let local_addr = parts[4];
        let port_str = ADDRESS_REGEX
            .captures(local_addr)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str());

        let port: u16 = match port_str.and_then(|s| s.parse::<u16>().ok()) {
            Some(p) => p,
            None => return None,
        };

        // Extract PID from process info (column 6): users:(("sshd",pid=788,fd=3))
        let process_info = parts.get(6).unwrap_or(&"");
        let pid = PID_REGEX
            .captures(process_info)
            .and_then(|caps| caps.get(1))
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(0);

        if pid == 0 || port == 0 {
            return None;
        }

        Some((
            pid,
            PortInfo {
                port,
                protocol: protocol.to_string(),
                state: state.to_string(),
            },
        ))
    }

    fn detect_managers(&self, process: &mut ProcessInfo) {
        for manager in &self.managers {
            if manager.detect(process.pid) {
                process.managers.push(manager.clone_box());
            }
        }
    }
}
