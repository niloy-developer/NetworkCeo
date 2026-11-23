
use clap::{Parser, Subcommand};

mod commands;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "A long about")]
struct Nccli {

  #[command(subcommand)]
    command: Commands,
}
#[derive(Debug, Subcommand)]
enum Commands {
  // Connection Management
    List {
      #[arg(short, long)]
      active: bool,
      #[arg(short, long)]
      fields: Option<String>,
    },
    On{
      id: String
    },
    Off {
      id: String
    },
    Delete {
      id: String
    },
    Clone {
      id: String,
      name: String
    },
    // Dns {
    //   On hold currently some feture i will add here
    // }

    // Wi-Fi & Hotspot
    
}

fn main(){
  let nccli = Nccli::parse();

  match nccli.command {
    Commands::List { active, fields  } => {
     let data = commands::connections::list(active, fields);
     print!("{}", data);
    }

    Commands::On { id } => {
      let data = commands::connections::of_connection(&id, true);
      print!("{}", data);
    }

    Commands::Off { id } => {
      let data = commands::connections::of_connection(&id, false);
      print!("{}", data);
    }
    Commands::Delete { id } => {
      let data = commands::connections::delete_cn(&id);
      print!("{}", data);
    }
    Commands::Clone { id, name } => {
      let data = commands::connections::clone_cn(id, name);
    }
  }

}
