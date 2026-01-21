use crate::error::KillError;
use crate::process_info::ProcessInfo;
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::io::{self, Write};

pub struct ProcessKiller;

impl ProcessKiller {
    pub fn kill_process(process: &ProcessInfo) -> Result<(), KillError> {
        if let Some(warning) = process.get_warning() {
            println!("{}", warning);
        } else {
            println!(
                "プロセス {} ({}) を終了します。よろしいですか？ (y/N):",
                process.pid, process.process_name
            );
        }

        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if !input.trim().to_lowercase().starts_with('y') {
            println!("終了をキャンセルしました");
            return Err(KillError::Cancelled);
        }

        signal::kill(Pid::from_raw(process.pid as i32), Signal::SIGTERM)
            .map_err(|e| KillError::KillFailed(e.to_string()))?;

        println!("✓ プロセス {} を正常に終了しました", process.pid);
        Ok(())
    }

    pub fn kill_multiple(processes: &[ProcessInfo]) -> Result<(), KillError> {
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
