use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

/// Returns the application data directory (e.g., ~/.local/share/muse).
pub fn data_dir() -> Result<PathBuf> {
    let base = if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            PathBuf::from(xdg)
        } else {
            default_home_subpath(".local/share")?
        }
    } else {
        default_home_subpath(".local/share")?
    };

    let dir = base.join("muse");
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create data directory: {}", dir.display()))?;
    Ok(dir)
}

/// Returns the application cache directory (e.g., ~/.cache/muse).
pub fn cache_dir() -> Result<PathBuf> {
    let base = if let Ok(xdg) = env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            PathBuf::from(xdg)
        } else {
            default_home_subpath(".cache")?
        }
    } else {
        default_home_subpath(".cache")?
    };

    let dir = base.join("muse");
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create cache directory: {}", dir.display()))?;
    Ok(dir)
}

/// Returns the SQLite database file path.
pub fn database_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("muse.db"))
}

/// Returns the cached album artwork directory path.
pub fn artwork_cache_dir() -> Result<PathBuf> {
    let dir = cache_dir()?.join("artwork");
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create artwork cache directory: {}", dir.display()))?;
    Ok(dir)
}

fn default_home_subpath(subpath: &str) -> Result<PathBuf> {
    let home = env::var("HOME").context("HOME environment variable is not set")?;
    Ok(PathBuf::from(home).join(subpath))
}
