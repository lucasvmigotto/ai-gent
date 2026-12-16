//! Windows handle-relative source reads. Runtime qualification requires Windows tests.
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::fs::{Dir, OpenOptions};
use std::io::Read;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path};

const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const REPARSE_POINT: u32 = 0x0400;

fn checked_directory(directory: &Dir) -> Result<(), String> {
    let metadata = directory
        .try_clone()
        .map_err(|_| "source directory unavailable")?
        .into_std_file()
        .metadata()
        .map_err(|_| "source metadata unavailable")?;
    if !metadata.is_dir() || metadata.file_attributes() & REPARSE_POINT != 0 {
        return Err("source directory is not a regular directory".into());
    }
    Ok(())
}

pub(super) fn read(
    root: &Path,
    components: &[Component<'_>],
    limit: u64,
) -> Result<String, String> {
    if components
        .iter()
        .any(|part| part.as_os_str().to_string_lossy().contains(':'))
    {
        return Err("alternate streams are not permitted".into());
    }
    // Open the explicit root itself without following a final reparse point.
    let root_file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(OPEN_REPARSE_POINT | BACKUP_SEMANTICS)
        .open(root)
        .map_err(|_| "root unavailable")?;
    let mut directory = Dir::from_std_file(root_file);
    checked_directory(&directory)?;
    for part in &components[..components.len().saturating_sub(1)] {
        directory = directory
            .open_dir_nofollow(part.as_os_str())
            .map_err(|_| "source directory unavailable")?;
        checked_directory(&directory)?;
    }
    let leaf = components.last().ok_or("invalid source path")?;
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    let file = directory
        .open_with(leaf.as_os_str(), &options)
        .map_err(|_| "source unavailable")?
        .into_std();
    let metadata = file.metadata().map_err(|_| "source metadata unavailable")?;
    if !metadata.is_file() || metadata.file_attributes() & REPARSE_POINT != 0 {
        return Err("source is not a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| "source read failed")?;
    if bytes.len() as u64 > limit {
        return Err("source exceeds byte limit".into());
    }
    super::decode_source(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read_source(root: &Path, source: &str, limit: u64) -> Result<String, String> {
        super::super::read_bounded(root, Path::new(source), limit)
    }
    #[test]
    fn regular_files_and_forbidden_windows_names() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("source"), "inside").unwrap();
        assert_eq!(read_source(root.path(), "source", 6).unwrap(), "inside");
        assert!(read_source(root.path(), "source", 5).is_err());
        for name in [
            "source:stream",
            "CON",
            "NUL",
            "C:source",
            "../source",
            "\\\\.\\pipe\\fixture",
        ] {
            assert!(
                read_source(root.path(), name, 100).is_err(),
                "forbidden fixture {name}"
            );
        }
        assert!(read_source(root.path(), ".", 100).is_err());
    }
    #[test]
    fn source_symlinks_and_junctions_are_not_followed() {
        use std::os::windows::fs::{symlink_dir, symlink_file};
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("source"), "outside").unwrap();
        symlink_file(outside.path().join("source"), root.path().join("link"))
            .expect("Windows qualification needs symlink creation permission");
        symlink_dir(outside.path(), root.path().join("directory-link"))
            .expect("Windows qualification needs directory symlink permission");
        assert!(read_source(root.path(), "link", 100).is_err());
        assert!(read_source(root.path(), "directory-link/source", 100).is_err());
        // Fixed PowerShell program; paths are values in the child environment, never code.
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", "$ErrorActionPreference='Stop'; New-Item -ItemType Junction -Path $env:AI_GENT_TEST_LINK -Target $env:AI_GENT_TEST_TARGET | Out-Null"])
            .env("AI_GENT_TEST_LINK", root.path().join("junction"))
            .env("AI_GENT_TEST_TARGET", outside.path())
            .output().unwrap();
        assert!(output.status.success(), "junction fixture creation failed");
        assert!(read_source(root.path(), "junction/source", 100).is_err());
    }
}
