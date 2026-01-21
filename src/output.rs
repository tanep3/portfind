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
                command: truncate_string(&p.command, 50),
                user: p.user.clone(),
                manager: p.manager_display(),
            }
        })
        .collect();

    let table = Table::new(rows).to_string();
    println!("{}", table);
}

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len])
    }
}
