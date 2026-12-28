use std::env;
use std::io;
use std::path::PathBuf;
use std::process;

use attendance_register::cli;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let default_dir = env::var("ATTENDANCE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("register-data"));

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    if let Err(e) = cli::run(&args, default_dir, &mut handle) {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}
