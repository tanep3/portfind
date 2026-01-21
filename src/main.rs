mod cli;
mod error;
mod killer;
mod managers;
mod output;
mod process_info;
mod search;

use clap::Parser;
use cli::Args;

fn main() {
    let args = Args::parse();
    let search_engine = search::SearchEngine::new();

    if let Err(e) = run(&args, &search_engine) {
        eprintln!("エラー: {}", e);
        std::process::exit(1);
    }
}

fn run(args: &Args, search_engine: &search::SearchEngine) -> Result<(), error::PortfindError> {
    let mode = args.search_mode();
    let processes = search_engine.execute(&mode, args)?;

    if processes.is_empty() {
        return Ok(());
    }

    output::print_processes(&processes);

    if args.kill {
        if processes.len() == 1 {
            killer::ProcessKiller::kill_process(&processes[0])?;
        } else {
            killer::ProcessKiller::kill_multiple(&processes)?;
        }
    }

    Ok(())
}
