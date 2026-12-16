//! Unix test adapter for verifying a segmented journal relative to a trusted directory handle.
//!
//! Opened directories pin the inodes used for later lookups. The adapter assumes a
//! private store with no mount changes, and checks permissions at open time. A writer
//! or an actor with the same UID can still change contents. Coherent snapshot locking,
//! unreferenced-object inventory and manifest history remain separate work.
use super::super::{Result, corrupt, io_error, limit};
use super::sources::{PrefixClaim, verify_source_bytes};
use super::{Head, MAX_HEAD, MAX_MANIFEST, digest, parse_canonical, parse_metadata};
use rustix::fs::{Mode, OFlags, openat};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use uuid::Uuid;

fn verify_store(
    repository: &File,
    repository_id: Uuid,
    registration_claims: &[PrefixClaim],
    observation_claims: &[PrefixClaim],
) -> Result<()> {
    let mut directory = open_directory(repository, ".ai-gent").map_err(io_error)?;
    for name in ["usage", "journal", "v2"] {
        directory = open_directory(&directory, name).map_err(io_error)?;
    }
    verify_journal(
        &directory,
        repository_id,
        registration_claims,
        observation_claims,
    )
}

fn verify_journal(
    directory: &File,
    repository_id: Uuid,
    registration_claims: &[PrefixClaim],
    observation_claims: &[PrefixClaim],
) -> Result<()> {
    let head_bytes = read_metadata(directory, "HEAD.json", MAX_HEAD)?;
    let head: Head = parse_canonical(&head_bytes)?;
    if head.storage_schema_version != 2 || head.generation == 0 || !digest(&head.manifest_digest) {
        return Err(corrupt());
    }
    let hex = &head.manifest_digest["sha256:".len()..];
    let manifest_bytes = read_metadata(
        &open_directory(directory, "manifests").map_err(io_error)?,
        &format!("{hex}.json"),
        MAX_MANIFEST,
    )?;

    // Parsing here supplies the bounded, validated ownership map for the opener.
    // The reader verifier still checks the original metadata and all source bytes.
    let manifest = parse_metadata(&head_bytes, &manifest_bytes, repository_id)?;
    let registrations = open_directory(directory, "registrations").map_err(io_error)?;
    let observations = open_directory(directory, "observations").map_err(io_error)?;
    let mut objects = BTreeMap::new();
    for (stream, parent) in [
        (&manifest.streams.registrations, &registrations),
        (&manifest.streams.observations, &observations),
    ] {
        for object in &stream.closed {
            objects.insert(object.object_id, parent);
        }
        objects.insert(stream.active.object_id, parent);
    }
    verify_source_bytes(
        &head_bytes,
        &manifest_bytes,
        repository_id,
        registration_claims,
        observation_claims,
        |id| {
            let parent = objects.get(&id).ok_or(io::ErrorKind::InvalidData)?;
            open_file(parent, &format!("{id}.jsonl"))
        },
    )
}

fn open_directory(parent: &File, name: &str) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let directory = File::from(openat(parent, name, flags, Mode::empty())?);
    let metadata = directory.metadata()?;
    if metadata.mode() & 0o7777 != 0o700 || metadata.uid() != rustix::process::getuid().as_raw() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(directory)
}

fn open_file(parent: &File, name: &str) -> io::Result<File> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(openat(parent, name, flags, Mode::empty())?);
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // A hard-link-based publisher must have removed its temporary link before
    // verification can succeed. This is an open-time check, like the mode check.
    if metadata.mode() & 0o7777 != 0o600
        || metadata.uid() != rustix::process::getuid().as_raw()
        || metadata.nlink() != 1
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

fn read_metadata(parent: &File, name: &str, maximum: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_file(parent, name)
        .map_err(io_error)?
        .take(maximum as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    if bytes.len() > maximum {
        return Err(limit());
    }
    Ok(bytes)
}

#[path = "segmented_files_tests.rs"]
mod tests;
