use thiserror::Error;

#[derive(Error, Debug)]
pub enum PortfindError {
    #[error("ポート {0} は使用されていません")]
    PortNotFound(u16),

    #[error("アプリ名 '{0}' のプロセスが見つかりません")]
    AppNameNotFound(String),

    #[error("使用中のポートはありません")]
    NoPortsInUse,

    #[error("--list と --kill は同時に使用できません")]
    ListAndKillConflict,

    #[error("コマンド実行エラー: {0}")]
    CommandError(#[from] std::io::Error),

    #[error("プロセス情報の取得に失敗しました: {0}")]
    ProcessInfoError(String),

    #[error("killエラー: {0}")]
    KillError(#[from] KillError),
}

impl From<String> for PortfindError {
    fn from(msg: String) -> Self {
        PortfindError::ProcessInfoError(msg)
    }
}

#[derive(Error, Debug)]
pub enum KillError {
    #[error("終了をキャンセルしました")]
    Cancelled,

    #[error("無効なPIDが入力されました")]
    InvalidPidInput,

    #[error("プロセスの終了に失敗しました: {0}")]
    KillFailed(String),

    #[error("権限がありません")]
    PermissionDenied,

    #[error("{0}")]
    Io(#[from] std::io::Error),
}
