use anyhow::Result;
use clap::Parser;
mod cli;
mod info;
mod convert;
mod resize;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Resize {
            input,
            width,
            height,
        } => {
            resize::resize(&input, width, height)?;
        }

        Commands::Convert {
            input,
            format,
            quality,
        } => {
            if format.to_lowercase() != "webp" {
        anyhow::bail!("Only WebP conversion is supported currently");
            }

            convert::convert(&input , quality)?;
                }

        Commands::Info { input } => {
            info::inspect(&input)?;
        }
    }

    Ok(())
}