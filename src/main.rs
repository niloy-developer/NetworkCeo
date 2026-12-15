mod core;
mod nm;
mod cli;
mod ui;

use zbus::Connection;
use clap::Parser;

use crate::cli::command::Nccli;
use crate::cli::parser::parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if let Err(e) = run().await{
        ui::err(&e.to_string());
        std::process::exit(1);
    }

    Ok(())
}

async fn run() -> anyhow::Result<()> {
    let nccli = Nccli::parse();
    let conn = Connection::system().await?;

    parser(nccli, conn).await?;

    Ok(())
}
