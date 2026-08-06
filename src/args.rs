//! Command line parsing for the hex dump viewer.

/// Runtime configuration collected from the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub path: String,
    pub width: usize,
    pub skip: u64,
    pub group: usize,
    pub show_ascii: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            path: String::new(),
            width: 16,
            skip: 0,
            group: 8,
            show_ascii: true,
        }
    }
}

pub const MAX_WIDTH: usize = 64;
pub const MAX_GROUP: usize = 32;

pub const USAGE: &str = "\
usage: hexd <file> [options]

options:
  --width N    bytes per line, 1..=64 (default 16)
  --skip N     byte offset to start at (default 0)
  --group N    bytes per visual group, 1..=32 (default 8)
  --no-ascii   omit the ASCII gutter
  -h, --help   print this message

exit codes: 0 ok, 1 read error, 2 usage error
";

/// Reasons an argument list cannot be turned into [`Options`].
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    MissingPath,
    UnexpectedArgument(String),
    UnknownFlag(String),
    MissingValue(&'static str),
    BadNumber { flag: &'static str, value: String },
    OutOfRange { flag: &'static str, min: usize, max: usize },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::MissingPath => write!(f, "error: no input file given"),
            ParseError::UnexpectedArgument(arg) => write!(f, "error: unexpected argument {arg}"),
            ParseError::UnknownFlag(flag) => write!(f, "error: unknown flag {flag}"),
            ParseError::MissingValue(flag) => write!(f, "error: {flag} needs a value"),
            ParseError::BadNumber { flag, value } => {
                write!(f, "error: {flag} expects a number, got {value}")
            }
            ParseError::OutOfRange { flag, min, max } => {
                write!(f, "error: {flag} must be between {min} and {max}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse the arguments that follow the program name.
pub fn parse_args<I>(args: I) -> Result<Options, ParseError>
where
    I: IntoIterator<Item = String>,
{
    let mut opts = Options::default();
    let mut path: Option<String> = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--no-ascii" => opts.show_ascii = false,
            "--width" => {
                let raw = iter.next().ok_or(ParseError::MissingValue("--width"))?;
                opts.width = number("--width", &raw)?;
                if opts.width == 0 || opts.width > MAX_WIDTH {
                    return Err(ParseError::OutOfRange {
                        flag: "--width",
                        min: 1,
                        max: MAX_WIDTH,
                    });
                }
            }
            "--skip" => {
                let raw = iter.next().ok_or(ParseError::MissingValue("--skip"))?;
                opts.skip = number("--skip", &raw)? as u64;
            }
            "--group" => {
                let raw = iter.next().ok_or(ParseError::MissingValue("--group"))?;
                opts.group = number("--group", &raw)?;
                if opts.group == 0 || opts.group > MAX_GROUP {
                    return Err(ParseError::OutOfRange {
                        flag: "--group",
                        min: 1,
                        max: MAX_GROUP,
                    });
                }
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(ParseError::UnknownFlag(other.to_string()));
            }
            other => {
                if path.is_some() {
                    return Err(ParseError::UnexpectedArgument(other.to_string()));
                }
                path = Some(other.to_string());
            }
        }
    }
    opts.path = path.ok_or(ParseError::MissingPath)?;
    Ok(opts)
}

fn number(flag: &'static str, value: &str) -> Result<usize, ParseError> {
    value.parse::<usize>().map_err(|_| ParseError::BadNumber {
        flag,
        value: value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(argv: &[&str]) -> Result<Options, ParseError> {
        parse_args(argv.iter().map(|value| value.to_string()))
    }

    #[test]
    fn defaults_are_applied() {
        let opts = parse(&["notes.bin"]).unwrap();
        assert_eq!(opts.path, "notes.bin");
        assert_eq!(opts.width, 16);
        assert_eq!(opts.group, 8);
        assert_eq!(opts.skip, 0);
        assert!(opts.show_ascii);
    }

    #[test]
    fn flags_override_defaults() {
        let argv = ["a.bin", "--width", "8", "--skip", "32", "--group", "4", "--no-ascii"];
        let opts = parse(&argv).unwrap();
        assert_eq!(opts.width, 8);
        assert_eq!(opts.skip, 32);
        assert_eq!(opts.group, 4);
        assert!(!opts.show_ascii);
    }

    #[test]
    fn zero_width_is_rejected() {
        assert_eq!(
            parse(&["a.bin", "--width", "0"]),
            Err(ParseError::OutOfRange { flag: "--width", min: 1, max: MAX_WIDTH })
        );
    }

    #[test]
    fn unknown_flag_is_reported() {
        assert_eq!(
            parse(&["a.bin", "--colour"]),
            Err(ParseError::UnknownFlag("--colour".to_string()))
        );
    }

    #[test]
    fn missing_path_is_reported() {
        assert_eq!(parse(&["--width", "8"]), Err(ParseError::MissingPath));
    }
}
