use clap::Parser;
use std::io::{BufRead, BufReader};

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    /// The pattern to look for
    pattern: String,
    /// The path to the file to read
    file_path: std::path::PathBuf,
}

fn main() -> Result<(), std::io::Error> {
    let args = Cli::parse();

    let f = std::fs::File::open(&args.file_path)?;
    let mut reader = BufReader::new(f);
    let mut line = String::new();

    while reader.read_line(&mut line)? != 0 {
        if line.contains(&args.pattern) {
            print!("{}", line); // avoid double newline
        }
        line.clear();
    }

    Ok(())
}
