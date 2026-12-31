use anyhow::Context;
use clap::Parser;
use simple_logger::SimpleLogger;

use crate::engine::core::SmgnEngineConfig;
use crate::engine::core::run_engine_sdl3;

pub mod cli;
pub mod cli_aseprite;
pub mod constants;
pub mod engine;
pub mod main_loop;
pub mod math;
pub mod project;
pub mod sys;
pub mod utils;

fn print_info() {
    println!("{} {}", env!("CARGO_CRATE_NAME"), env!("CARGO_PKG_VERSION"));
}

fn main() -> anyhow::Result<()> {
    print_info();

    SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .with_colors(true)
        .env()
        .without_timestamps()
        .init()
        .context("failed to initialize simple_logger")?;

    let cli = cli::Cli::parse();

    use cli::Commands;
    match dbg!(cli).command {
        Commands::Run => {
            run_engine_sdl3(SmgnEngineConfig::default())?;
        }
        Commands::ReadProject { path } => {
            let project = project::Project::new(&path)
                .with_context(|| format!("failed to load project from {path:?}"))?;

            println!("The project is: {project:#?}");
        }
        Commands::ReadAsset { path } => {
            let asset = project::assets::Asset::read(&path)
                .with_context(|| format!("failed to load asset from {path:?}"))?;

            println!("The asset is: {asset:#?}");
        }
        Commands::ReadAseprite { path } => {
            let aseprite_file = samagon_aseprite::read_file(&path)
                .with_context(|| format!("failed to read aseprite file from {path:?}"))?;

            println!("Aseprite file is: {aseprite_file:#?}");
        }
        Commands::Aseprite(aseprite_args) => {
            cli_aseprite::main(aseprite_args).context("failed to execute Aseprite subcommand")?
        }
    }

    Ok(())
}
