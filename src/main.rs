
use clap::{Parser, Subcommand};

mod backend;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "A long about")]
struct Nccli {

  #[command(subcommand)]
    command: Commands,
}
#[derive(Debug, Subcommand)]
enum Commands {
    List {
      #[arg(short, long)]
      active: bool,
      #[arg(short, long)]
      fields: Option<String>
    },
    On{
      id: String
    },
    Off {
      id: String
    }
}

fn main(){
  let nccli = Nccli::parse();

  match nccli.command {
    Commands::List { active, fields } => {
     let data = backend::process::list(active, fields);
     print!("{}", data);
    }

    Commands::On { id } => {
      let data = backend::process::of_connection(&id, true);
      print!("{}", data);
    }

    Commands::Off { id } => {
      let data = backend::process::of_connection(&id, false);
      print!("{}", data);
    }
  }

}
