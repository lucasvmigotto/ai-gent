//! Test-only source-byte and frame-envelope verifier for the proposed segmented format.
//!
//! Readers are supplied by the caller. This module does not open paths, validate
//! payload domain semantics, authenticate a provider, or enable runtime storage v2.
use super::super::{Result, corrupt, frames::Frames, io_error, limit};
use super::{Stream, canonical, digest, hash, parse_metadata};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{self, BufReader, Read};
use uuid::Uuid;

const MAX_CLAIMS: usize = 4096;
const BUFFER: usize = 64 * 1024;

pub(super) struct PrefixClaim {
    sequence: u64,
    raw_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema_version: u32,
    sequence: u64,
    payload_bytes: usize,
    checksum: String,
    payload: Value,
}

/// Verify supplied object bytes and prefix claims only, returning no partial success.
/// Metadata is checked before readers are opened. Neither a successful byte check
/// nor an injected reader proves filesystem safety, migration provenance or usage truth.
fn verify_source_bytes<R: Read>(
    head: &[u8],
    manifest: &[u8],
    repository_id: Uuid,
    registration_claims: &[PrefixClaim],
    observation_claims: &[PrefixClaim],
    mut open: impl FnMut(Uuid) -> io::Result<R>,
) -> Result<()> {
    visit_source_bytes(
        head,
        manifest,
        repository_id,
        registration_claims,
        observation_claims,
        &mut open,
        |_, _| Ok(()),
    )
}

pub(super) fn visit_source_bytes<R: Read>(
    head: &[u8],
    manifest: &[u8],
    repository_id: Uuid,
    registration_claims: &[PrefixClaim],
    observation_claims: &[PrefixClaim],
    mut open: impl FnMut(Uuid) -> io::Result<R>,
    mut visit: impl FnMut(bool, &[u8]) -> Result<()>,
) -> Result<()> {
    let manifest = parse_metadata(head, manifest, repository_id)?;
    if registration_claims.len() > MAX_CLAIMS || observation_claims.len() > MAX_CLAIMS {
        return Err(limit());
    }
    // Validate both claim inventories before reading any source; the maps are bounded.
    let registrations = claims(registration_claims, manifest.streams.registrations.sequence)?;
    let observations = claims(observation_claims, manifest.streams.observations.sequence)?;
    verify_stream(
        &manifest.streams.registrations,
        registrations,
        &mut open,
        &mut |line| visit(true, line),
    )?;
    verify_stream(
        &manifest.streams.observations,
        observations,
        &mut open,
        &mut |line| visit(false, line),
    )
}

fn claims(input: &[PrefixClaim], last: u64) -> Result<BTreeMap<u64, String>> {
    let mut result = BTreeMap::new();
    for claim in input {
        if claim.sequence > last || !digest(&claim.raw_sha256) {
            return Err(corrupt());
        }
        if let Some(previous) = result.insert(claim.sequence, claim.raw_sha256.clone())
            && previous != claim.raw_sha256
        {
            return Err(corrupt());
        }
    }
    if let Some(empty) = result.remove(&0)
        && empty != hash(b"")
    {
        return Err(corrupt());
    }
    Ok(result)
}

#[derive(Clone, Copy)]
struct Object<'a> {
    id: Uuid,
    first: u64,
    last: u64,
    bytes: u64,
    count: u64,
    raw_sha256: &'a str,
}

struct StreamCheck {
    sequence: u64,
    logical_hash: Sha256,
    claims: BTreeMap<u64, String>,
}

fn verify_stream<R: Read>(
    stream: &Stream,
    claims: BTreeMap<u64, String>,
    open: &mut impl FnMut(Uuid) -> io::Result<R>,
    visit: &mut impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut check = StreamCheck {
        sequence: 0,
        logical_hash: Sha256::new(),
        claims,
    };
    for object in &stream.closed {
        check.object(
            Object {
                id: object.object_id,
                first: object.first_sequence,
                last: object.last_sequence,
                bytes: object.byte_length,
                count: object.frame_count,
                raw_sha256: &object.raw_sha256,
            },
            open,
            visit,
        )?;
    }
    let active = &stream.active;
    let count = stream
        .sequence
        .checked_sub(check.sequence)
        .ok_or_else(corrupt)?;
    check.object(
        Object {
            id: active.object_id,
            first: active.first_sequence,
            last: active.committed_sequence,
            bytes: active.committed_bytes,
            count,
            raw_sha256: &active.committed_raw_sha256,
        },
        open,
        visit,
    )?;
    if check.sequence != stream.sequence || !check.claims.is_empty() {
        return Err(corrupt());
    }
    Ok(())
}

impl StreamCheck {
    fn object<R: Read>(
        &mut self,
        object: Object<'_>,
        open: &mut impl FnMut(Uuid) -> io::Result<R>,
        visit: &mut impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        if object.first != self.sequence.checked_add(1).ok_or_else(corrupt)? {
            return Err(corrupt());
        }
        let reader = open(object.id).map_err(io_error)?;
        // One byte beyond the declared boundary detects extra data, including valid
        // uncommitted active frames. Take bounds actual reads, not merely allocations.
        let bound = object.bytes.checked_add(1).ok_or_else(limit)?;
        let mut frames =
            Frames::with_limit(BufReader::with_capacity(BUFFER, reader.take(bound)), bound);
        let mut raw = Sha256::new();
        let mut bytes = 0_u64;
        let mut count = 0_u64;
        while let Some(line) = frames.next()? {
            bytes = bytes
                .checked_add(line.len() as u64)
                .and_then(|n| n.checked_add(1))
                .ok_or_else(limit)?;
            if bytes > object.bytes {
                return Err(corrupt());
            }
            let frame: Envelope = serde_json::from_slice(line).map_err(|_| corrupt())?;
            let next = self.sequence.checked_add(1).ok_or_else(corrupt)?;
            if frame.schema_version != 1 || frame.sequence != next {
                return Err(corrupt());
            }
            let payload = canonical(&frame.payload)?;
            if payload.len() != frame.payload_bytes || hash(&payload) != frame.checksum {
                return Err(corrupt());
            }
            visit(line)?;
            // Hash literal serialization and its newline, never a reserialized frame
            // or a concatenation of object digest strings.
            raw.update(line);
            raw.update(b"\n");
            self.logical_hash.update(line);
            self.logical_hash.update(b"\n");
            self.sequence = next;
            count = count.checked_add(1).ok_or_else(limit)?;
            if let Some(expected) = self.claims.remove(&next)
                && expected != format!("sha256:{:x}", self.logical_hash.clone().finalize())
            {
                return Err(corrupt());
            }
        }
        if bytes != object.bytes
            || count != object.count
            || self.sequence != object.last
            || format!("sha256:{:x}", raw.finalize()) != object.raw_sha256
        {
            return Err(corrupt());
        }
        Ok(())
    }
}

#[path = "segmented_sources_tests.rs"]
mod tests;
