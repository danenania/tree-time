use chrono::{DateTime, Utc};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::time::UNIX_EPOCH;

/// Options for configuring tree-time behavior
#[napi(object)]
#[derive(Debug, Default, Clone)]
pub struct JsOptions {
    /// Exclude paths matching the given glob patterns
    pub exclude: Option<Vec<String>>,
    /// Include only paths matching the given glob patterns
    pub include: Option<Vec<String>>,
    /// Whether to follow symlinks
    pub follow_symlinks: Option<bool>,
    /// Exclude paths based on .gitignore file if present
    pub gitignore: Option<bool>,
    /// Ignore hidden files (like dotfiles)
    pub ignore_hidden: Option<bool>,
    /// Maximum depth of subdirectories to traverse
    pub max_depth: Option<u32>,
    /// Number of worker threads (automatic if omitted)
    pub threads: Option<u32>,
    /// Timeout in milliseconds
    pub timeout_ms: Option<u32>,
    /// Current working directory to use with relative paths
    pub cwd: Option<String>,
}

impl From<JsOptions> for tree_time_core::Options {
    fn from(js_opts: JsOptions) -> Self {
        let mut opts = tree_time_core::Options::default();

        if let Some(exclude) = js_opts.exclude {
            opts = opts.exclude(exclude);
        }
        if let Some(include) = js_opts.include {
            opts = opts.include(include);
        }
        if let Some(follow_symlinks) = js_opts.follow_symlinks {
            opts = opts.follow_symlinks(follow_symlinks);
        }
        if let Some(gitignore) = js_opts.gitignore {
            opts = opts.gitignore(gitignore);
        }
        if let Some(ignore_hidden) = js_opts.ignore_hidden {
            opts = opts.ignore_hidden(ignore_hidden);
        }
        if let Some(max_depth) = js_opts.max_depth {
            opts = opts.max_depth(Some(max_depth as usize));
        }
        if let Some(threads) = js_opts.threads {
            opts = opts.threads(Some(threads as usize));
        }
        if let Some(timeout_ms) = js_opts.timeout_ms {
            opts = opts.timeout(Some(std::time::Duration::from_millis(timeout_ms as u64)));
        }
        if let Some(cwd) = js_opts.cwd {
            opts = opts.cwd(cwd);
        }

        opts
    }
}

fn convert_error(err: tree_time_core::Error) -> napi::Error {
    match err {
        tree_time_core::Error::Timeout => {
            napi::Error::from_reason("timeout")
        }
        tree_time_core::Error::NoneChecked => {
            napi::Error::from_reason("no paths were checked")
        }
        tree_time_core::Error::InvalidParams { message } => {
            napi::Error::from_reason(format!("invalid parameters: {}", message))
        }
        tree_time_core::Error::InvalidGlob { pattern, message, .. } => {
            napi::Error::from_reason(format!("invalid glob pattern {}: {}", pattern, message))
        }
        tree_time_core::Error::CompileFilters { message, .. } => {
            napi::Error::from_reason(format!("failed to compile filters: {}", message))
        }
        tree_time_core::Error::Io(io_err) => {
            napi::Error::from_reason(io_err.to_string())
        }
    }
}

// Task for latest_mtime (returns BigInt nanoseconds)
pub struct LatestMtimeTask {
    paths: Vec<String>,
    opts: tree_time_core::Options,
}

#[napi]
impl Task for LatestMtimeTask {
    type Output = u128;
    type JsValue = BigInt;

    fn compute(&mut self) -> Result<Self::Output> {
        let system_time = tree_time_core::latest_mtime(&self.paths, &self.opts)
            .map_err(convert_error)?;

        let nanos = system_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| napi::Error::from_reason("timestamp before UNIX epoch"))?
            .as_nanos();

        Ok(nanos)
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(BigInt::from(output))
    }
}

/// Returns the latest modification time as nanoseconds since UNIX epoch (as BigInt)
///
/// This function runs asynchronously to avoid blocking the event loop.
#[napi]
pub fn latest_mtime(paths: Vec<String>, options: Option<JsOptions>) -> AsyncTask<LatestMtimeTask> {
    let opts: tree_time_core::Options = options.unwrap_or_default().into();
    AsyncTask::new(LatestMtimeTask { paths, opts })
}

// Task for latest_mtime_ms (returns number milliseconds)
pub struct LatestMtimeMsTask {
    paths: Vec<String>,
    opts: tree_time_core::Options,
}

#[napi]
impl Task for LatestMtimeMsTask {
    type Output = u64;
    type JsValue = f64;

    fn compute(&mut self) -> Result<Self::Output> {
        let system_time = tree_time_core::latest_mtime(&self.paths, &self.opts)
            .map_err(convert_error)?;

        let nanos = system_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| napi::Error::from_reason("timestamp before UNIX epoch"))?
            .as_nanos();

        // Truncate to milliseconds (floor division)
        let ms = (nanos / 1_000_000) as u64;
        Ok(ms)
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output as f64)
    }
}

/// Returns the latest modification time as milliseconds since UNIX epoch (as number)
///
/// This function runs asynchronously to avoid blocking the event loop.
#[napi]
pub fn latest_mtime_ms(paths: Vec<String>, options: Option<JsOptions>) -> AsyncTask<LatestMtimeMsTask> {
    let opts: tree_time_core::Options = options.unwrap_or_default().into();
    AsyncTask::new(LatestMtimeMsTask { paths, opts })
}

// Task for latest_mtime_rfc3339 (returns RFC3339 string)
pub struct LatestMtimeRfc3339Task {
    paths: Vec<String>,
    opts: tree_time_core::Options,
}

#[napi]
impl Task for LatestMtimeRfc3339Task {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> Result<Self::Output> {
        let system_time = tree_time_core::latest_mtime(&self.paths, &self.opts)
            .map_err(convert_error)?;

        let nanos = system_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| napi::Error::from_reason("timestamp before UNIX epoch"))?
            .as_nanos();

        // Convert to seconds and nanoseconds
        let secs = (nanos / 1_000_000_000) as i64;
        let nsecs = (nanos % 1_000_000_000) as u32;

        let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
            .ok_or_else(|| napi::Error::from_reason("invalid timestamp"))?;

        Ok(format!("{}", dt.format("%Y-%m-%dT%H:%M:%S%.9fZ")))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

/// Returns the latest modification time as an RFC3339 UTC timestamp string with nanosecond precision
///
/// This function runs asynchronously to avoid blocking the event loop.
#[napi]
pub fn latest_mtime_rfc3339(paths: Vec<String>, options: Option<JsOptions>) -> AsyncTask<LatestMtimeRfc3339Task> {
    let opts: tree_time_core::Options = options.unwrap_or_default().into();
    AsyncTask::new(LatestMtimeRfc3339Task { paths, opts })
}

// Task for latest_mtime_date (returns JavaScript Date)
pub struct LatestMtimeDateTask {
    paths: Vec<String>,
    opts: tree_time_core::Options,
}

#[napi]
impl Task for LatestMtimeDateTask {
    type Output = DateTime<Utc>;
    type JsValue = DateTime<Utc>;

    fn compute(&mut self) -> Result<Self::Output> {
        let system_time = tree_time_core::latest_mtime(&self.paths, &self.opts)
            .map_err(convert_error)?;

        let nanos = system_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| napi::Error::from_reason("timestamp before UNIX epoch"))?
            .as_nanos();

        // Convert to seconds and nanoseconds
        let secs = (nanos / 1_000_000_000) as i64;
        let nsecs = (nanos % 1_000_000_000) as u32;

        let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
            .ok_or_else(|| napi::Error::from_reason("invalid timestamp"))?;

        Ok(dt)
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

/// Returns the latest modification time as a JavaScript Date object
///
/// This function runs asynchronously to avoid blocking the event loop.
#[napi]
pub fn latest_mtime_date(paths: Vec<String>, options: Option<JsOptions>) -> AsyncTask<LatestMtimeDateTask> {
    let opts: tree_time_core::Options = options.unwrap_or_default().into();
    AsyncTask::new(LatestMtimeDateTask { paths, opts })
}
