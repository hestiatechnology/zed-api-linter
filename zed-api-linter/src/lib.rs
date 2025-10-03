use zed_extension_api::{self as zed, Result};

struct ApiLinterExtension;

impl zed::Extension for ApiLinterExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: "/home/danielpereira/Desktop/Projetos/api-linter-server/target/debug/api-linter-server".to_string(),
            args: vec![],
            env: Default::default(),
        })
    }
}

zed::register_extension!(ApiLinterExtension);