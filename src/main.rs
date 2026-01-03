mod constants;
mod r#move;

use r#move::move_command;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    // Moving pictures to per-date directories.
    Move {
        #[arg(short, long)]
        from: PathBuf,

        #[arg(short, long)]
        to: PathBuf,

        #[arg(short, long, default_value_t = false)]
        apply: bool,
    },
}

fn main() -> Result<(), std::io::Error> {
    let cli = Cli::parse();

    let mut result = Ok(());
    match &cli.command {
        Some(Commands::Move { from, to, apply }) => {
            println!("Moving pictures to per-date directories.");
            result = move_command(from, to, *apply, false);
        }
        None => {}
    }

    result
}
