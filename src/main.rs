use std::io;
use std::process::ExitCode;

use wpilog2json::{Error, run};

fn main() -> ExitCode {
    #[cfg(target_os = "linux")]
    unsafe {
        libc::fcntl(1, libc::F_SETPIPE_SZ, 1 << 20);
    }
    match run(std::env::args_os().skip(1), &mut io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Error::Usage(help, message)) => {
            let usage = help
                .lines()
                .find(|l| l.starts_with("Usage:"))
                .unwrap_or_default();
            eprintln!("error: {message}\n\n{usage}\n\nFor more information, try '--help'.");
            ExitCode::from(2)
        }
        Err(Error::Fatal(message)) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
