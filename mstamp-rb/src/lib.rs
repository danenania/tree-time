use chrono::{DateTime, Utc};
use magnus::{Error, RHash, Value, define_module, exception, function, prelude::*, TryConvert};
use std::time::UNIX_EPOCH;

/// Parse Ruby options hash into Rust Options struct
fn parse_options(rb_opts: Value) -> Result<mstamp_core::Options, Error> {
    let mut opts = mstamp_core::Options::default();

    if !rb_opts.is_nil() {
        let hash: RHash = TryConvert::try_convert(rb_opts)?;

        // Parse exclude patterns
        if let Some(exclude_val) = hash.get(magnus::Symbol::new("exclude")) {
            if !exclude_val.is_nil() {
                let exclude: Vec<String> = TryConvert::try_convert(exclude_val)?;
                opts = opts.exclude(exclude);
            }
        }

        // Parse include patterns
        if let Some(include_val) = hash.get(magnus::Symbol::new("include")) {
            if !include_val.is_nil() {
                let include: Vec<String> = TryConvert::try_convert(include_val)?;
                opts = opts.include(include);
            }
        }

        // Parse follow_symlinks
        if let Some(follow_symlinks_val) = hash.get(magnus::Symbol::new("follow_symlinks")) {
            if !follow_symlinks_val.is_nil() {
                let follow_symlinks: bool = TryConvert::try_convert(follow_symlinks_val)?;
                opts = opts.follow_symlinks(follow_symlinks);
            }
        }

        // Parse gitignore
        if let Some(gitignore_val) = hash.get(magnus::Symbol::new("gitignore")) {
            if !gitignore_val.is_nil() {
                let gitignore: bool = TryConvert::try_convert(gitignore_val)?;
                opts = opts.gitignore(gitignore);
            }
        }

        // Parse ignore_hidden
        if let Some(ignore_hidden_val) = hash.get(magnus::Symbol::new("ignore_hidden")) {
            if !ignore_hidden_val.is_nil() {
                let ignore_hidden: bool = TryConvert::try_convert(ignore_hidden_val)?;
                opts = opts.ignore_hidden(ignore_hidden);
            }
        }

        // Parse max_depth
        if let Some(max_depth_val) = hash.get(magnus::Symbol::new("max_depth")) {
            if !max_depth_val.is_nil() {
                let depth: u64 = TryConvert::try_convert(max_depth_val)?;
                opts = opts.max_depth(Some(depth as usize));
            }
        }

        // Parse threads
        if let Some(threads_val) = hash.get(magnus::Symbol::new("threads")) {
            if !threads_val.is_nil() {
                let thread_count: u64 = TryConvert::try_convert(threads_val)?;
                opts = opts.threads(Some(thread_count as usize));
            }
        }

        // Parse timeout_ms
        if let Some(timeout_ms_val) = hash.get(magnus::Symbol::new("timeout_ms")) {
            if !timeout_ms_val.is_nil() {
                let ms: u64 = TryConvert::try_convert(timeout_ms_val)?;
                opts = opts.timeout(Some(std::time::Duration::from_millis(ms)));
            }
        }

        // Parse cwd
        if let Some(cwd_val) = hash.get(magnus::Symbol::new("cwd")) {
            if !cwd_val.is_nil() {
                let cwd_str: String = TryConvert::try_convert(cwd_val)?;
                opts = opts.cwd(cwd_str);
            }
        }
    }

    Ok(opts)
}

/// Convert Rust Error to Ruby exception
fn convert_error(err: mstamp_core::Error) -> Error {
    match err {
        mstamp_core::Error::Timeout => {
            // Timeout::Error in Ruby
            let timeout_class = magnus::eval("Timeout::Error").unwrap();
            Error::new(timeout_class, "timeout")
        }
        mstamp_core::Error::NoneChecked => {
            Error::new(exception::arg_error(), "no paths were checked")
        }
        mstamp_core::Error::InvalidParams { message } => {
            Error::new(exception::arg_error(), format!("invalid parameters: {}", message))
        }
        mstamp_core::Error::InvalidGlob { pattern, message, .. } => {
            Error::new(exception::arg_error(), format!("invalid glob pattern {}: {}", pattern, message))
        }
        mstamp_core::Error::CompileFilters { message, .. } => {
            Error::new(exception::arg_error(), format!("failed to compile filters: {}", message))
        }
        mstamp_core::Error::Io(io_err) => {
            Error::new(exception::runtime_error(), io_err.to_string())
        }
    }
}

/// Returns the latest modification time as nanoseconds since UNIX epoch (as Integer)
fn latest_mtime(paths: Vec<String>, options: Value) -> Result<u128, Error> {
    let opts = parse_options(options)?;

    let system_time = mstamp_core::latest_mtime(&paths, &opts)
        .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::new(exception::runtime_error(), "timestamp before UNIX epoch"))?
        .as_nanos();

    Ok(nanos)
}

/// Returns the latest modification time as milliseconds since UNIX epoch (as Integer)
fn latest_mtime_ms(paths: Vec<String>, options: Value) -> Result<u64, Error> {
    let opts = parse_options(options)?;

    let system_time = mstamp_core::latest_mtime(&paths, &opts)
        .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::new(exception::runtime_error(), "timestamp before UNIX epoch"))?
        .as_nanos();

    // Floor division to milliseconds
    let ms = (nanos / 1_000_000) as u64;

    Ok(ms)
}

/// Returns the latest modification time as a UTC Time object
fn latest_mtime_time(paths: Vec<String>, options: Value) -> Result<Value, Error> {
    let opts = parse_options(options)?;

    let system_time = mstamp_core::latest_mtime(&paths, &opts)
        .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::new(exception::runtime_error(), "timestamp before UNIX epoch"))?
        .as_nanos();

    // Convert to seconds and microseconds (Ruby Time supports microseconds, not nanoseconds)
    let secs = (nanos / 1_000_000_000) as i64;
    let usecs = ((nanos % 1_000_000_000) / 1_000) as i64;

    // Create Ruby Time object: Time.at(secs, usecs, :usec).utc
    let time_class = magnus::class::time();
    let time: Value = time_class.funcall("at", (secs, usecs, magnus::Symbol::new("usec")))?;
    let utc_time: Value = time.funcall("utc", ())?;

    Ok(utc_time)
}

/// Returns the latest modification time as an RFC3339 UTC timestamp string
fn latest_mtime_rfc3339(paths: Vec<String>, options: Value) -> Result<String, Error> {
    let opts = parse_options(options)?;

    let system_time = mstamp_core::latest_mtime(&paths, &opts)
        .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::new(exception::runtime_error(), "timestamp before UNIX epoch"))?
        .as_nanos();

    // Convert to seconds and nanoseconds
    let secs = (nanos / 1_000_000_000) as i64;
    let nsecs = (nanos % 1_000_000_000) as u32;

    let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
        .ok_or_else(|| Error::new(exception::runtime_error(), "invalid timestamp"))?;

    // Format as RFC3339 with nanosecond precision
    Ok(format!("{}", dt.format("%Y-%m-%dT%H:%M:%S%.9fZ")))
}

#[magnus::init]
fn init() -> Result<(), Error> {
    let module = define_module("Mstamp")?;
    module.define_module_function("latest_mtime", function!(latest_mtime, 2))?;
    module.define_module_function("latest_mtime_ms", function!(latest_mtime_ms, 2))?;
    module.define_module_function("latest_mtime_time", function!(latest_mtime_time, 2))?;
    module.define_module_function("latest_mtime_rfc3339", function!(latest_mtime_rfc3339, 2))?;
    Ok(())
}
