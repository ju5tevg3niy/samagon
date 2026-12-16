use anyhow::Context;

use samagon_aseprite::AsepriteFile;

use crate::cli::AsepriteArgs;
use crate::cli::AsepriteCommand;
use crate::cli::AsepriteCommonArgs;

mod info;
mod view;

pub fn main(args: AsepriteArgs) -> anyhow::Result<()> {
    match args.command {
        AsepriteCommand::Info(aseprite_common_args) => {
            info::main(&aseprite_common_args).context("failed to execute Info command")?;
        }
        AsepriteCommand::View(aseprite_common_args) => {
            view::main(&aseprite_common_args).context("failed to execute View command")?;
        }
    }

    Ok(())
}

fn load_file(aseprite_common_args: &AsepriteCommonArgs) -> anyhow::Result<AsepriteFile> {
    samagon_aseprite::read_file(&aseprite_common_args.path).context("failed to load Aseprite file")
}
