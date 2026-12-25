use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "pixlr")]
#[command(about = "A simple image processing CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Resize {
        input: String,

        #[arg(long)]
        width: Option<u32>,

        #[arg(long)]
        height: Option<u32>,
    },

    Convert {
        input: String,

        #[arg(long)]
        format: String,

        #[arg(long, default_value_t = 80)]
        quality: u8,
    },

    Info {
        input : String,
    }
}

