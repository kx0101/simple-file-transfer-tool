use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "file-transfer")]
#[command(about = "file transfer tool example")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Server {
        #[arg(short, long, default_value = "8080")]
        port: u16,

        #[arg(short, long, default_value = "./received")]
        output: PathBuf,
    },
    Send {
        #[arg(short, long)]
        server: String,

        file: PathBuf,
    },
}
