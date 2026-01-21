use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "portfind")]
#[command(
    about = "ポート番号とアプリ名を双方向検索するCLIツール",
    long_about = None
)]
pub struct Args {
    /// 使用中のポートを一覧表示
    #[arg(short = 'l', long = "list", conflicts_with = "kill")]
    pub list: bool,

    /// ポート番号を指定してプロセスを検索
    #[arg(short = 'p', long = "port", value_name = "PORT")]
    pub port: Option<u16>,

    /// 検索結果のプロセスを終了
    #[arg(short = 'k', long = "kill", conflicts_with = "list")]
    pub kill: bool,

    /// アプリ名（部分一致）を指定して検索
    #[arg(value_name = "APP_NAME")]
    pub app_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    List,
    Port,
    AppName,
}

impl Args {
    pub fn search_mode(&self) -> SearchMode {
        if self.list {
            SearchMode::List
        } else if self.port.is_some() {
            SearchMode::Port
        } else {
            SearchMode::AppName
        }
    }
}
