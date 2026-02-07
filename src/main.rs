use std::env;
use std::io::{self, Write, BufWriter};
use std::process;

const VERSION: &str = "0.1.0";

fn print_help() {
    println!("Usage: yes [STRING]...");
    println!("Repeatedly output a line with all specified STRING(s), or 'y'.");
    println!();
    println!("Options:");
    println!("      --help     display this help and exit");
    println!("      --version  output version information and exit");
}

fn print_version() {
    println!("yes {VERSION}");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    // Check for --help and --version
    if args.len() == 1 {
        match args[0].as_str() {
            "--help" => {
                print_help();
                process::exit(0);
            }
            "--version" => {
                print_version();
                process::exit(0);
            }
            _ => {}
        }
    }

    let line = if args.is_empty() {
        String::from("y")
    } else {
        args.join(" ")
    };

    // Use a large buffer for high throughput, matching GNU yes behavior.
    // Fill a buffer with repeated lines to minimize write syscalls.
    let stdout = io::stdout();
    let mut writer = BufWriter::with_capacity(64 * 1024, stdout.lock());

    let line_bytes = line.as_bytes();
    let newline = b"\n";

    // Pre-build a large block of repeated lines
    let mut block = Vec::new();
    while block.len() < 64 * 1024 {
        block.extend_from_slice(line_bytes);
        block.extend_from_slice(newline);
    }

    loop {
        if writer.write_all(&block).is_err() {
            break;
        }
    }
}
