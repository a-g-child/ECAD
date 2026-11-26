//! Staged UTF-8 report output, separate from authoritative project/library saves.
use std::{io::Write, path::Path};

/// Write generated CSV using a synchronized same-directory temporary file and replacement.
/// The caller owns destination consent and report freshness. Only `.csv` regular-file
/// destinations are accepted; symlinks are rejected. This is not a multi-writer lock
/// or a power-loss recovery guarantee. No project/checkpoint/history is changed.
/// # Errors
/// Returns invalid-destination or IO errors without truncating an existing output.
pub fn write_connection_csv(path: &Path, csv: &str) -> std::io::Result<()> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("csv"))
    {
        return Err(std::io::Error::other("Choose a .csv destination"));
    }
    match path.symlink_metadata() {
        Ok(meta) if !meta.file_type().is_file() => {
            return Err(std::io::Error::other(
                "Choose a regular CSV file, not a link or directory",
            ));
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(csv.as_bytes())?;
    staged.as_file().sync_all()?;
    staged.persist(path).map_err(|e| e.error)?;
    Ok(())
}
