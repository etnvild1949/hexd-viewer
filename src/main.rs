//! hexd - print a file as a hex dump with offsets and an ASCII gutter.

mod args;
mod dump;

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use args::{parse_args, Options, USAGE};
use dump::dump;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let opts = match parse_args(argv) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("{err}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&opts) {
        Ok(text) => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            if let Err(err) = handle.write_all(text.as_bytes()) {
                eprintln!("error: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}

fn run(opts: &Options) -> Result<String, String> {
    let data = read_input(&opts.path)?;
    let start = opts.skip.min(data.len() as u64) as usize;
    Ok(dump(&data[start..], opts, start as u64))
}

fn read_input(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut buffer = Vec::new();
        io::stdin()
            .read_to_end(&mut buffer)
            .map_err(|err| format!("error: stdin: {err}"))?;
        return Ok(buffer);
    }
    fs::read(path).map_err(|err| format!("error: {path}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_past_end_yields_empty_output() {
        let path = std::env::temp_dir().join("hexd_skip_probe.bin");
        fs::write(&path, b"abcd").unwrap();
        let opts = Options {
            path: path.to_string_lossy().into_owned(),
            skip: 4096,
            ..Options::default()
        };
        assert_eq!(run(&opts).unwrap(), "");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn missing_file_reports_an_error() {
        let opts = Options {
            path: "/nonexistent/hexd-missing.bin".to_string(),
            ..Options::default()
        };
        assert!(run(&opts).is_err());
    }
}
