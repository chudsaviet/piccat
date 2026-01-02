use std::path::PathBuf;

use clap::{Parser, Subcommand};

use std::fs;


// TODO: Get list of supported extensions from libraw?
const RAW_FILES: [&'static str; 6] = ["orf", "ori", "cr3", "dng", "arw", "nef"];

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
        directory: PathBuf,

        #[arg(short, long, default_value_t = false)]
        apply: bool,
    },
}

fn move_command(directory: &PathBuf, _: &bool) {
    if directory.to_str().is_none() {
        panic!("`directory` have empty value.")
    }
    if !directory.is_dir() {
        panic!("`{0}` is not a directory.", directory.to_str().unwrap())
    }
    

    let read_dir_result = fs::read_dir(directory);
    if read_dir_result.is_err() {
        panic!("Error reading `{0}`.", directory.to_str().unwrap())
    }
    println!("Reading directory `{0}`...", directory.to_str().unwrap());
    for entry in read_dir_result.unwrap() {
        if entry.is_err() {
            panic!("Error reading of an entry from `{0}`.", directory.to_str().unwrap())
        }
        
        let unwrapped_entry = entry.unwrap();
        if !unwrapped_entry.file_type().unwrap().is_file() {
            continue;
        }

        let file_path = unwrapped_entry.path();
        let extension = file_path.extension();
        if extension.is_none() {
            continue;
        }


        if RAW_FILES.contains(&extension.unwrap().to_ascii_lowercase().into_string().unwrap().as_str()) {
            println!("{0}", file_path.file_name().unwrap().to_ascii_lowercase().into_string().unwrap().as_str())
        }


    }
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Move { directory, apply }) => {
            println!("Moving pictures to per-date directories.");
            move_command(directory, apply);
        }
        None => {}
    }
}
