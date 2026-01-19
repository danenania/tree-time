use chrono::{DateTime, Utc};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use pyo3::exceptions::{PyValueError, PyTimeoutError, PyRuntimeError};
use std::time::UNIX_EPOCH;

/// Parse Python options dict into Rust Options struct
fn parse_options(py_opts: Option<&Bound<'_, PyDict>>) -> PyResult<tree_time_core::Options> {
    let mut opts = tree_time_core::Options::default();

    if let Some(dict) = py_opts {
        // Parse exclude patterns
        if let Ok(Some(exclude)) = dict.get_item("exclude") {
            let exclude_list: Vec<String> = exclude
                .downcast::<PyList>()?
                .iter()
                .map(|item| item.extract::<String>())
                .collect::<PyResult<Vec<String>>>()?;
            opts = opts.exclude(exclude_list);
        }

        // Parse include patterns
        if let Ok(Some(include)) = dict.get_item("include") {
            let include_list: Vec<String> = include
                .downcast::<PyList>()?
                .iter()
                .map(|item| item.extract::<String>())
                .collect::<PyResult<Vec<String>>>()?;
            opts = opts.include(include_list);
        }

        // Parse follow_symlinks
        if let Ok(Some(follow_symlinks)) = dict.get_item("follow_symlinks") {
            opts = opts.follow_symlinks(follow_symlinks.extract::<bool>()?);
        }

        // Parse gitignore
        if let Ok(Some(gitignore)) = dict.get_item("gitignore") {
            opts = opts.gitignore(gitignore.extract::<bool>()?);
        }

        // Parse ignore_hidden
        if let Ok(Some(ignore_hidden)) = dict.get_item("ignore_hidden") {
            opts = opts.ignore_hidden(ignore_hidden.extract::<bool>()?);
        }

        // Parse max_depth
        if let Ok(Some(max_depth)) = dict.get_item("max_depth") {
            let depth = max_depth.extract::<usize>()?;
            opts = opts.max_depth(Some(depth));
        }

        // Parse threads
        if let Ok(Some(threads)) = dict.get_item("threads") {
            let thread_count = threads.extract::<usize>()?;
            opts = opts.threads(Some(thread_count));
        }

        // Parse timeout_ms
        if let Ok(Some(timeout_ms)) = dict.get_item("timeout_ms") {
            let ms = timeout_ms.extract::<u64>()?;
            opts = opts.timeout(Some(std::time::Duration::from_millis(ms)));
        }

        // Parse cwd
        if let Ok(Some(cwd)) = dict.get_item("cwd") {
            let cwd_str = cwd.extract::<String>()?;
            opts = opts.cwd(cwd_str);
        }
    }

    Ok(opts)
}

/// Convert Rust Error to Python exception
fn convert_error(err: tree_time_core::Error) -> PyErr {
    match err {
        tree_time_core::Error::Timeout => {
            PyTimeoutError::new_err("timeout")
        }
        tree_time_core::Error::NoneChecked => {
            PyValueError::new_err("no paths were checked")
        }
        tree_time_core::Error::InvalidParams { message } => {
            PyValueError::new_err(format!("invalid parameters: {}", message))
        }
        tree_time_core::Error::InvalidGlob { pattern, message, .. } => {
            PyValueError::new_err(format!("invalid glob pattern {}: {}", pattern, message))
        }
        tree_time_core::Error::CompileFilters { message, .. } => {
            PyValueError::new_err(format!("failed to compile filters: {}", message))
        }
        tree_time_core::Error::Io(io_err) => {
            PyRuntimeError::new_err(io_err.to_string())
        }
    }
}

/// Returns the latest modification time as nanoseconds since UNIX epoch (as int)
///
/// Args:
///     *paths: Variable number of file/directory paths to check
///     **options: Optional keyword arguments for configuration
///
/// Returns:
///     int: Nanoseconds since UNIX epoch
///
/// Raises:
///     ValueError: If paths are invalid or glob patterns are malformed
///     TimeoutError: If the operation times out
///     RuntimeError: For other errors
///
/// Example:
///     >>> import tree_time
///     >>> ns = tree_time.latest_mtime("src", "README.md")
///     >>> print(f"Latest mtime: {ns} ns")
#[pyfunction]
#[pyo3(signature = (*paths, **options))]
fn latest_mtime(py: Python<'_>, paths: Vec<String>, options: Option<&Bound<'_, PyDict>>) -> PyResult<u128> {
    let opts = parse_options(options)?;

    // Release GIL during filesystem traversal so other Python threads can run
    let system_time = py.allow_threads(|| {
        tree_time_core::latest_mtime(&paths, &opts)
    })
    .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| PyRuntimeError::new_err("timestamp before UNIX epoch"))?
        .as_nanos();

    Ok(nanos)
}

/// Returns the latest modification time as milliseconds since UNIX epoch (as int)
///
/// Args:
///     *paths: Variable number of file/directory paths to check
///     **options: Optional keyword arguments for configuration
///
/// Returns:
///     int: Milliseconds since UNIX epoch (floor division of nanoseconds)
///
/// Raises:
///     ValueError: If paths are invalid or glob patterns are malformed
///     TimeoutError: If the operation times out
///     RuntimeError: For other errors
///
/// Example:
///     >>> import tree_time
///     >>> ms = tree_time.latest_mtime_ms("src")
///     >>> print(ms)
#[pyfunction]
#[pyo3(signature = (*paths, **options))]
fn latest_mtime_ms(py: Python<'_>, paths: Vec<String>, options: Option<&Bound<'_, PyDict>>) -> PyResult<u64> {
    let opts = parse_options(options)?;

    // Release GIL during filesystem traversal so other Python threads can run
    let system_time = py.allow_threads(|| {
        tree_time_core::latest_mtime(&paths, &opts)
    })
    .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| PyRuntimeError::new_err("timestamp before UNIX epoch"))?
        .as_nanos();

    // Floor division to milliseconds
    let ms = (nanos / 1_000_000) as u64;

    Ok(ms)
}

/// Returns the latest modification time as a UTC datetime object
///
/// Args:
///     *paths: Variable number of file/directory paths to check
///     **options: Optional keyword arguments for configuration
///
/// Returns:
///     datetime.datetime: Timezone-aware UTC datetime object
///
/// Raises:
///     ValueError: If paths are invalid or glob patterns are malformed
///     TimeoutError: If the operation times out
///     RuntimeError: For other errors
///
/// Example:
///     >>> import tree_time
///     >>> dt = tree_time.latest_mtime_datetime("src")
///     >>> print(dt.isoformat())
#[pyfunction]
#[pyo3(signature = (*paths, **options))]
fn latest_mtime_datetime(py: Python<'_>, paths: Vec<String>, options: Option<&Bound<'_, PyDict>>) -> PyResult<PyObject> {
    let opts = parse_options(options)?;

    // Release GIL during filesystem traversal so other Python threads can run
    let system_time = py.allow_threads(|| {
        tree_time_core::latest_mtime(&paths, &opts)
    })
    .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| PyRuntimeError::new_err("timestamp before UNIX epoch"))?
        .as_nanos();

    // Convert to seconds and nanoseconds
    let secs = (nanos / 1_000_000_000) as i64;
    let nsecs = (nanos % 1_000_000_000) as u32;

    let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
        .ok_or_else(|| PyRuntimeError::new_err("invalid timestamp"))?;

    // Convert chrono DateTime to Python datetime
    Ok(dt.into_py(py))
}

/// Returns the latest modification time as an RFC3339 UTC timestamp string
///
/// Args:
///     *paths: Variable number of file/directory paths to check
///     **options: Optional keyword arguments for configuration
///
/// Returns:
///     str: RFC3339 timestamp string with nanosecond precision and Z suffix
///
/// Raises:
///     ValueError: If paths are invalid or glob patterns are malformed
///     TimeoutError: If the operation times out
///     RuntimeError: For other errors
///
/// Example:
///     >>> import tree_time
///     >>> ts = tree_time.latest_mtime_rfc3339(".")
///     >>> print(ts)  # "2024-10-03T18:07:58.123456789Z"
#[pyfunction]
#[pyo3(signature = (*paths, **options))]
fn latest_mtime_rfc3339(py: Python<'_>, paths: Vec<String>, options: Option<&Bound<'_, PyDict>>) -> PyResult<String> {
    let opts = parse_options(options)?;

    // Release GIL during filesystem traversal so other Python threads can run
    let system_time = py.allow_threads(|| {
        tree_time_core::latest_mtime(&paths, &opts)
    })
    .map_err(convert_error)?;

    let nanos = system_time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| PyRuntimeError::new_err("timestamp before UNIX epoch"))?
        .as_nanos();

    // Convert to seconds and nanoseconds
    let secs = (nanos / 1_000_000_000) as i64;
    let nsecs = (nanos % 1_000_000_000) as u32;

    let dt = DateTime::<Utc>::from_timestamp(secs, nsecs)
        .ok_or_else(|| PyRuntimeError::new_err("invalid timestamp"))?;

    // Format as RFC3339 with nanosecond precision
    Ok(format!("{}", dt.format("%Y-%m-%dT%H:%M:%S%.9fZ")))
}

/// Fast, cross-language file mtime aggregation library
///
/// This module provides functions to get the latest modification time across
/// multiple files and directories with nanosecond precision.
#[pymodule]
fn tree_time(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(latest_mtime, m)?)?;
    m.add_function(wrap_pyfunction!(latest_mtime_ms, m)?)?;
    m.add_function(wrap_pyfunction!(latest_mtime_datetime, m)?)?;
    m.add_function(wrap_pyfunction!(latest_mtime_rfc3339, m)?)?;
    Ok(())
}
