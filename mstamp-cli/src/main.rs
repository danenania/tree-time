use chrono::{DateTime, Utc};
use clap::Parser;
use mstamp_core::{latest_mtime, Error, Options};
use std::process::ExitCode;
use std::time::{Duration, UNIX_EPOCH};

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Efficiently get the last modified time or fingerprint for one or more directory trees, files, or glob patterns"
)]
struct Args {
    /// One or more directories, files, or glob patterns (required)
    #[arg(value_name = "PATH", num_args = 1.., required = true)]
    paths: Vec<String>,

    /// Exclude paths matching the given glob patterns
    #[arg(
        short = 'x',
        long = "exclude",
        value_delimiter = ',',
        value_name = "GLOB"
    )]
    exclude: Vec<String>,

    /// Include only paths matching the given glob patterns
    #[arg(long = "include", value_delimiter = ',', value_name = "GLOB")]
    include: Vec<String>,

    /// Whether to follow symlinks
    #[arg(short = 'f', long = "follow")]
    follow_symlinks: bool,

    /// Exclude paths based on .gitignore file if present
    #[arg(long = "gitignore")]
    gitignore: bool,

    /// Ignore hidden files (like dotfiles)
    #[arg(long = "ignore-hidden")]
    ignore_hidden: bool,

    /// Maximum depth of subdirectories to traverse
    #[arg(long = "max-depth", value_name = "N")]
    max_depth: Option<usize>,

    /// Number of worker threads
    #[arg(long = "threads", value_name = "N")]
    threads: Option<usize>,

    /// Timeout in milliseconds
    #[arg(long = "timeout-ms", value_name = "MS")]
    timeout_ms: Option<u32>,

    /// Output milliseconds since UNIX epoch
    #[arg(long = "ms", conflicts_with = "date")]
    ms: bool,

    /// Output RFC3339 UTC timestamp with nanosecond precision
    #[arg(long = "date", conflicts_with = "ms")]
    date: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();

    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => e,
    }
}

fn run(args: Args) -> Result<(), ExitCode> {
    // Build options from CLI args
    let timeout = args.timeout_ms.map(|ms| Duration::from_millis(ms as u64));

    let opts = Options::default()
        .exclude(args.exclude)
        .include(args.include)
        .follow_symlinks(args.follow_symlinks)
        .gitignore(args.gitignore)
        .ignore_hidden(args.ignore_hidden)
        .max_depth(args.max_depth)
        .threads(args.threads)
        .timeout(timeout);

    // Call core library
    let result = latest_mtime(&args.paths, &opts).map_err(|err| match err {
        Error::Timeout => {
            eprintln!("error: timeout");
            ExitCode::from(124)
        }
        Error::InvalidParams { message } => {
            eprintln!("error: {}", message);
            ExitCode::from(2)
        }
        Error::NoneChecked => {
            eprintln!("error: no paths checked");
            ExitCode::from(2)
        }
        Error::InvalidGlob { which, pattern, message, .. } => {
            eprintln!("error: invalid glob pattern in {:?} - {}: {}", which, pattern, message);
            ExitCode::from(2)
        }
        Error::CompileFilters { message, .. } => {
            eprintln!("error: failed to compile filters: {}", message);
            ExitCode::from(2)
        }
        Error::Io(io_err) => {
            eprintln!("error: {}", io_err);
            ExitCode::from(1)
        }
    })?;

    // Format and output result
    let output = if args.ms {
        // Milliseconds since UNIX epoch
        let nanos = result.duration_since(UNIX_EPOCH)
            .map_err(|_| {
                eprintln!("error: timestamp before UNIX epoch");
                ExitCode::from(1)
            })?
            .as_nanos();
        let ms = nanos / 1_000_000;
        format!("{}", ms)
    } else if args.date {
        // RFC3339 UTC with nanosecond precision
        let nanos = result.duration_since(UNIX_EPOCH)
            .map_err(|_| {
                eprintln!("error: timestamp before UNIX epoch");
                ExitCode::from(1)
            })?
            .as_nanos();

        // Convert to seconds and nanoseconds
        let secs = (nanos / 1_000_000_000) as i64;
        let nsecs = (nanos % 1_000_000_000) as u32;

        let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
            .ok_or_else(|| {
                eprintln!("error: invalid timestamp");
                ExitCode::from(1)
            })?;

        format!("{}", dt.format("%Y-%m-%dT%H:%M:%S%.9fZ"))
    } else {
        // Default: nanoseconds since UNIX epoch
        let nanos = result.duration_since(UNIX_EPOCH)
            .map_err(|_| {
                eprintln!("error: timestamp before UNIX epoch");
                ExitCode::from(1)
            })?
            .as_nanos();
        format!("{}", nanos)
    };

    println!("{}", output);
    Ok(())
}
