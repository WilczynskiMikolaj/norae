use std::{
    env,
    fs,
    path::PathBuf,
};
use sha2::{Digest, Sha256};


pub fn cache_dir() -> std::io::Result<PathBuf> {
    let base = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".cache"))
        })
        .ok_or_else(|| std::io::Error::other("Cannot determine cache directory"))?;

    let dir = base.join("norae").join("album-covers");

    fs::create_dir_all(&dir)?;

    Ok(dir)
}

pub fn album_cover_cache_path(url: &str) -> std::io::Result<PathBuf> {
    let hash = Sha256::digest(url.as_bytes());

    let filename = hash
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    Ok(cache_dir()?.join(format!("{filename}.png")))
}