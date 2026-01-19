mod errors;
mod helpers;
mod options;
mod walk;

pub use errors::Error;

use ignore::WalkState;
pub use options::Options;
use portable_atomic::AtomicU128;
use std::{
    path::Path,
    sync::{atomic::Ordering, Arc},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tracing;
use walk::walk_paths;

pub fn latest_mtime<I, P>(paths: I, opts: &Options) -> Result<SystemTime, Error>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let current_latest = Arc::new(AtomicU128::new(0));
    let cl = Arc::clone(&current_latest);

    walk_paths(paths, opts, move |_entry, path, meta| {
        let Ok(mtime) = meta.modified().inspect_err(|err| {
            tracing::warn!(error=?err, path=%path.display(), "skipping path due to error getting mtime");
        }) else {
            return WalkState::Continue;
        };

        let to_compare = mtime.duration_since(UNIX_EPOCH).inspect_err(|err| {
            tracing::warn!(path=%path.display(), err=?err,  "mtime before UNIX_EPOCH; clamping");
        }).map(|d| d.as_nanos()).unwrap_or(0);

        cl.fetch_max(to_compare, Ordering::Relaxed);

        WalkState::Continue
    })?;

    let latest = current_latest.load(Ordering::Relaxed);

    // Split into whole seconds and remaining nanos
    let secs = (latest / 1_000_000_000) as u64;
    let nanos = (latest % 1_000_000_000) as u32;

    Ok(UNIX_EPOCH + Duration::new(secs, nanos))
}
