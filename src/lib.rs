//! Starts HARK's language server, `hark lsp`, for Zed.

use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, Command, LanguageServerId, Result, Worktree};

const NOT_FOUND: &str = "`hark` is not on the PATH. Install it with \
    `cargo install --locked hark-cli`, or set `lsp.hark.binary.path` in Zed's settings.";

struct Hark;

impl zed::Extension for Hark {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)?.binary;
        let (path, arguments, env) = match binary {
            Some(binary) => (binary.path, binary.arguments, binary.env),
            None => (None, None, None),
        };
        Ok(Command {
            command: path.or_else(|| worktree.which("hark")).ok_or(NOT_FOUND)?,
            args: arguments.unwrap_or_else(|| vec!["lsp".to_owned()]),
            env: env.unwrap_or_default().into_iter().collect(),
        })
    }
}

zed::register_extension!(Hark);
