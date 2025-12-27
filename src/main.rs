use crate::client::run_client;
use crate::server::run_server;
use clap::Parser;
use std::io;

use cli::{Cli, Commands};

mod cli;
mod client;
mod constants;
mod protocol;
mod server;

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server { port, output } => run_server(port, output)?,
        Commands::Send { server, file } => run_client(&server, file)?,
    }

    Ok(())
}
