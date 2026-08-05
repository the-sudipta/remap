use std::{
    fs,
    path::{Path, PathBuf},
};

use chrono::Local;

pub fn create_backup(destination: &Path) -> Result<PathBuf, String> {
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    let backup_dir = parent.join(".remap_backups");
    fs::create_dir_all(&backup_dir)
        .map_err(|error| format!("Could not create the backup folder: {error}"))?;
    let stem = destination
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("destination");
    let extension = destination
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("xlsx");
    let timestamp = Local::now().format("%Y%m%d-%H%M%S-%3f");
    let backup = backup_dir.join(format!("{stem}.backup-{timestamp}.{extension}"));
    fs::copy(destination, &backup)
        .map_err(|error| format!("Could not create the safety backup: {error}"))?;
    Ok(backup)
}
