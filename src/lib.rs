//! Starts HARK's language server, `hark lsp`, for Zed.

use zed_extension_api::{self as zed, Command, LanguageServerId, Result, Worktree};

const NOT_FOUND: &str = "`hark` is not on the PATH. Install it with \
    `cargo install --locked hark-cli`, or set both `path` and `arguments` in Zed's settings: \
    \"lsp\": { \"hark\": { \"binary\": { \"path\": \"/path/to/hark\", \"arguments\": [\"lsp\"] } } }";

struct Hark;

impl zed::Extension for Hark {
    fn new() -> Self {
        Self
    }

    /// Zed does not call this if its settings have a path for the server.
    fn language_server_command(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        Ok(Command {
            command: worktree.which("hark").ok_or(NOT_FOUND)?,
            args: vec!["lsp".to_owned()],
            env: Vec::new(),
        })
    }
}

zed::register_extension!(Hark);
