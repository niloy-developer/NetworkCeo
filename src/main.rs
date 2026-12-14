mod core;
mod nm;
mod cli;

use zbus::Connection;
use clap::Parser;

use crate::cli::command::Nccli;
use crate::cli::parser::parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let nccli = Nccli::parse();
    let conn = Connection::system().await?;

    parser(nccli, conn).await?;

    Ok(())
}
