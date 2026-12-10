use std::path::PathBuf;

use clap::Args;
use clap::Parser;
use clap::Subcommand;

#[derive(Debug, Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Run,
    ReadProject { path: String },
    ReadAsset { path: String },
    ReadAseprite { path: String },
    Aseprite(AsepriteArgs),
}

#[derive(Debug, Args)]
pub struct AsepriteArgs {
    #[command(subcommand)]
    pub command: AsepriteCommand,
}

#[derive(Debug, Args)]
pub struct AsepriteCommonArgs {
    pub path: PathBuf,
}

#[derive(Debug, Subcommand)]
pub enum AsepriteCommand {
    Info(AsepriteCommonArgs),
    View(AsepriteCommonArgs),
}
