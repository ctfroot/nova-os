mod cli;
mod identity;
mod osrelease;
mod sysinfo;
mod welcome;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("novactl: {err}");
            ExitCode::FAILURE
        }
    }
}
