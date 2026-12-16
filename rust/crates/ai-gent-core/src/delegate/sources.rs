//! Source verification (spec 041, T012a, trial 1 finding 1): a delegate can state a conclusion whose
//! cited sources, read fully, say otherwise. For a claim that decides a verdict the supervisor
//! re-fetches the cited sources and compares.
//!
//! The comparison is deliberately narrow: it takes the claim's checkable terms (backticked or
//! double-quoted text, numbers, versions, identifiers such as `RUSTSEC-2020-0010`, paths and crate
//! names) and asks whether each appears in a fetched source, with the surrounding words so a person
//! sees how the source phrases it. It cannot tell a claim from its negation: present terms are not
//! proof of support, absent ones are proof of a gap. The supervisor still reads the excerpts.
//!
//! Fetching is a local file or, for `http(s)://`, the `curl` binary; the comparison core is pure.
use super::{Error, Res};
use regex::Regex;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Component, Path};
use std::sync::OnceLock;

/// Largest source read, in bytes.
pub const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// What the comparison found for one claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// Every term appears in at least one source.
    AllTermsPresent,
    /// Some terms appear, some do not.
    SomeTermsPresent,
    /// No term appears in any source.
    NoTermsPresent,
    /// The claim has no checkable term, so nothing can be compared.
    NoTerms,
    /// No source could be fetched.
    Unavailable,
}

/// A source after fetching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    /// Local retrieval observation time in UTC.
    pub observed_at: String,
    /// The URL or path as cited.
    pub source: String,
    /// Its text, or why it could not be read.
    pub text: Result<String, String>,
}

/// Where one term was seen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hit {
    /// The source.
    pub source: String,
    /// The words around the first occurrence.
    pub excerpt: String,
}

/// One checkable term of the claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TermResult {
    /// The term as the claim wrote it.
    pub term: String,
    /// Where it appears (empty: nowhere).
    pub found_in: Vec<Hit>,
}

/// The comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Version of the lexical report; historical unversioned reports are not v1.
    pub schema_version: u32,
    /// Digest of the exact UTF-8 claim bytes.
    pub claim_digest: String,
    /// Exact claim supplied for this lexical observation.
    pub claim: String,
    /// Semantic review is a separate operation.
    pub semantic_assessment: SemanticAssessment,

    /// The outcome.
    pub outcome: Outcome,
    /// Each term of the claim.
    pub terms: Vec<TermResult>,
    /// Sources that could not be fetched, with the reason.
    pub unreachable: Vec<String>,
    /// Observations of exact source bytes; source versions are unknown.
    pub sources: Vec<SourceObservation>,
}

/// No semantic decision is produced by lexical matching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SemanticAssessment {
    /// Always not-assessed for this lexical operation.
    pub status: &'static str,
    /// No evaluator identity is asserted.
    pub identity: Option<String>,
}

/// An observed source, never a semantic certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceObservation {
    /// Caller supplied source identifier.
    pub source: String,
    /// SHA-256 of exact valid UTF-8 bytes, null if unavailable.
    pub digest: Option<String>,
    /// UTC observation time in RFC 3339 format.
    pub observed_at: String,
    /// Unknown source version.
    pub version: Option<String>,
    /// Sanitized failure reason, null for available sources.
    pub unavailable_reason: Option<String>,
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("static pattern"))
}

/// The checkable terms of a claim, in order of first appearance, without duplicates.
#[must_use]
fn terms(claim: &str) -> Vec<String> {
    static QUOTED: OnceLock<Regex> = OnceLock::new();
    static IDENT: OnceLock<Regex> = OnceLock::new();
    static NUM: OnceLock<Regex> = OnceLock::new();
    let mut found: Vec<(usize, String)> = Vec::new();
    for c in re(&QUOTED, r#"`([^`\n]+)`|"([^"\n]+)""#)
        .captures_iter(claim)
        .take(257)
    {
        if let Some(m) = c.get(1).or_else(|| c.get(2)) {
            found.push((m.start(), m.as_str().trim().to_string()));
        }
    }
    for m in re(&IDENT, r"[A-Za-z0-9]+(?:(?:[-_./]|::)[A-Za-z0-9]+)+")
        .find_iter(claim)
        .take(257)
    {
        found.push((m.start(), m.as_str().trim_end_matches(".x").to_string()));
    }
    for m in re(&NUM, r"[0-9]+(?:[.,][0-9]+)*%?")
        .find_iter(claim)
        .take(257)
    {
        found.push((
            m.start(),
            m.as_str().trim_end_matches(['.', ',']).to_string(),
        ));
    }

    found.sort_by_key(|(i, _)| *i);
    let mut out: Vec<String> = Vec::new();
    for (_, t) in found {
        if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(&t)) {
            out.push(t);
        }
    }
    // A term wholly inside a longer one (a version inside an advisory id) adds nothing.
    let longer = out.clone();
    out.retain(|t| {
        !longer
            .iter()
            .any(|o| o.len() > t.len() && o.to_lowercase().contains(&t.to_lowercase()))
    });
    out
}

fn excerpt(text: &str, at: usize, len: usize) -> String {
    let mut lo = at.saturating_sub(60);
    let mut hi = (at + len + 60).min(text.len());
    while !text.is_char_boundary(lo) {
        lo -= 1;
    }
    while !text.is_char_boundary(hi) {
        hi += 1;
    }
    text[lo..hi]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first place `term` stands alone (not inside a longer word or number) in `text`.
fn find_term(text: &str, term: &str) -> Option<usize> {
    let hay = text.to_lowercase();
    let needle = term.to_lowercase();
    // Lowercasing can change byte offsets for exotic text; compare only when the lengths agree.
    if hay.len() != text.len() {
        return None;
    }
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    let mut from = 0;
    while let Some(i) = hay[from..].find(&needle) {
        let at = from + i;
        let before = hay[..at].chars().next_back();
        let after = hay[at + needle.len()..].chars().next();
        // "0.3" must not match inside "10.35"; a trailing "." or "," is prose, not part of it.
        let after_ok = edge(after)
            || (matches!(after, Some('.' | ',' | '-'))
                && edge(hay[at + needle.len() + 1..].chars().next()));
        if edge(before) && after_ok {
            return Some(at);
        }
        from = at + needle.len().max(1);
    }
    None
}

/// Compare a claim with the fetched sources.
#[must_use]
fn compare(claim: &str, sources: &[Fetched]) -> Report {
    let unreachable: Vec<String> = sources
        .iter()
        .filter_map(|s| s.text.as_ref().err().map(|e| format!("{}: {e}", s.source)))
        .collect();
    let readable: Vec<(&str, &str)> = sources
        .iter()
        .filter_map(|s| s.text.as_deref().ok().map(|t| (s.source.as_str(), t)))
        .collect();
    let ts = terms(claim);
    let results: Vec<TermResult> = ts
        .into_iter()
        .map(|term| TermResult {
            found_in: readable
                .iter()
                .filter_map(|(src, text)| {
                    find_term(text, &term).map(|at| Hit {
                        source: (*src).to_string(),
                        excerpt: excerpt(text, at, term.len()),
                    })
                })
                .collect(),
            term,
        })
        .collect();
    let seen = results.iter().filter(|t| !t.found_in.is_empty()).count();
    let outcome = if readable.is_empty() {
        Outcome::Unavailable
    } else if results.is_empty() {
        Outcome::NoTerms
    } else if seen == results.len() {
        Outcome::AllTermsPresent
    } else if seen == 0 {
        Outcome::NoTermsPresent
    } else {
        Outcome::SomeTermsPresent
    };
    Report {
        schema_version: 1,
        claim_digest: digest(claim.as_bytes()),
        claim: claim.to_string(),
        semantic_assessment: SemanticAssessment {
            status: "not-assessed",
            identity: None,
        },
        outcome,
        terms: results,
        unreachable,
        sources: sources
            .iter()
            .map(|s| SourceObservation {
                source: s.source.clone(),
                digest: s.text.as_ref().ok().map(|t| digest(t.as_bytes())),
                observed_at: s.observed_at.clone(),
                version: None,
                unavailable_reason: s.text.as_ref().err().cloned(),
            })
            .collect(),
    }
}

/// Read a bounded regular file below an explicit root, without following symlinks.
/// Unix and Windows walk directory handles; unsupported hosts fail explicitly.
pub fn read_bounded(root: &Path, path: &Path, limit: u64) -> Result<String, String> {
    if root.as_os_str().len() > 4096 || path.as_os_str().len() > 4096 {
        return Err("source path limit exceeded".into());
    }
    let relative = if path.is_absolute() {
        path.strip_prefix(root).map_err(|_| "source outside root")?
    } else {
        path
    };
    let components: Vec<_> = relative.components().collect();
    if components.is_empty()
        || components
            .iter()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("invalid source path".into());
    }
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, OFlags, open, openat};
        let mut dir = open(
            root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| "root unavailable")?;
        for component in &components[..components.len() - 1] {
            dir = openat(
                &dir,
                component.as_os_str(),
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| "source directory unavailable")?;
        }
        let fd = openat(
            &dir,
            components.last().ok_or("invalid source path")?.as_os_str(),
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| "source unavailable")?;
        let file = std::fs::File::from(fd);
        if !file
            .metadata()
            .map_err(|_| "source metadata unavailable")?
            .is_file()
        {
            return Err("source is not a regular file".into());
        }
        let mut bytes = Vec::new();
        file.take(limit.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|_| "source read failed")?;
        if bytes.len() as u64 > limit {
            return Err("source exceeds byte limit".into());
        }
        decode_source(bytes)
    }
    #[cfg(windows)]
    {
        windows::read(root, &components, limit)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = limit;
        Err("bounded source access unsupported on this platform".into())
    }
}

fn decode_source(bytes: Vec<u8>) -> Result<String, String> {
    let text = String::from_utf8(bytes).map_err(|_| "source is not UTF-8")?;
    if text.contains('\0') {
        return Err("source contains binary NUL bytes".into());
    }
    Ok(text)
}

fn stop_fetch(child: &mut std::process::Child) {
    #[cfg(unix)]
    if let Some(pid) = rustix::process::Pid::from_raw(child.id().cast_signed()) {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
    let _ = child.kill();
}

fn fetch_url(url: &str) -> Result<String, String> {
    fetch_url_using(url, Path::new("curl"), std::time::Duration::from_secs(30))
}

fn fetch_url_using(
    url: &str,
    executable: &Path,
    timeout: std::time::Duration,
) -> Result<String, String> {
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    let mut command = Command::new(executable);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--max-time",
            "30",
            "--max-filesize",
            &MAX_BYTES.to_string(),
            "--",
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "fetch process unavailable")?;
    let mut stdout = child.stdout.take().ok_or("fetch pipe unavailable")?;
    let (tx, rx) = mpsc::sync_channel(1);
    // The reader has a hard byte bound. Unix timeout cleanup kills the helper process group.
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.by_ref().take(MAX_BYTES + 1).read_to_end(&mut bytes);
        let _ = tx.send((result, bytes));
    });
    let deadline = Instant::now() + timeout;
    loop {
        if Instant::now() >= deadline {
            stop_fetch(&mut child);
            let _ = child.wait();
            return Err("source fetch timed out".into());
        }
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok((read, bytes)) => {
                if read.is_err() || bytes.len() as u64 > MAX_BYTES {
                    stop_fetch(&mut child);
                    let _ = child.wait();
                    return Err("source fetch failed or exceeds byte limit".into());
                }
                loop {
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            return if status.success() {
                                decode_source(bytes)
                            } else {
                                Err("source fetch failed".into())
                            };
                        }
                        Ok(None) if Instant::now() < deadline => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        _ => {
                            stop_fetch(&mut child);
                            let _ = child.wait();
                            return Err("source fetch failed or timed out".into());
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => {
                stop_fetch(&mut child);
                let _ = child.wait();
                return Err("source fetch failed".into());
            }
        }
    }
}

/// Fetch every source and compare.
///
/// # Errors
/// [`Error::Invalid`] when no source is given.
pub fn verify(claim: &str, sources: &[String]) -> Res<Report> {
    let root = std::env::current_dir().map_err(|_| Error::Invalid("root unavailable".into()))?;
    verify_at(&root, claim, sources)
}

/// Verify sources under the selected local root.
pub fn verify_at(root: &Path, claim: &str, sources: &[String]) -> Res<Report> {
    if claim.len() > 1024 * 1024
        || sources.len() > 8
        || sources.iter().any(|source| source.len() > 4096)
    {
        return Err(Error::Invalid("source or claim limit exceeded".into()));
    }
    if sources.is_empty() {
        return Err(Error::Invalid("verify-sources needs a source".into()));
    }
    // Reject before duplicate/subterm comparisons; count raw candidates conservatively.
    for pattern in [
        r#"`([^`\n]+)`|"([^"\n]+)""#,
        r"[A-Za-z0-9]+(?:(?:[-_./]|::)[A-Za-z0-9]+)+",
        r"[0-9]+(?:[.,][0-9]+)*%?",
    ] {
        let regex =
            Regex::new(pattern).map_err(|_| Error::Invalid("term pattern unavailable".into()))?;
        let mut count = 0;
        for m in regex.find_iter(claim) {
            count += 1;
            if count > 256 || m.len() > 4096 {
                return Err(Error::Invalid("claim term limit exceeded".into()));
            }
        }
    }
    let ts = terms(claim);
    if ts.len() > 256 || ts.iter().any(|t| t.len() > 4096) {
        return Err(Error::Invalid("claim term limit exceeded".into()));
    }
    let fetched: Vec<Fetched> = sources
        .iter()
        .map(|source| {
            let text = if source.starts_with("http://") || source.starts_with("https://") {
                fetch_url(source)
            } else {
                read_bounded(
                    root,
                    Path::new(source.strip_prefix("file://").unwrap_or(source)),
                    MAX_BYTES,
                )
            };
            Fetched {
                source: source.clone(),
                text,
                observed_at: crate::guard::grant::now_utc(),
            }
        })
        .collect();
    let report = compare(claim, &fetched);
    check_report_size(&report)?;
    Ok(report)
}

// Count the actual JSON encoding without allocating a second report-sized buffer.
fn check_report_size(report: &Report) -> Res<()> {
    struct Budget(usize);
    impl std::io::Write for Budget {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self
                .0
                .checked_add(bytes.len())
                .filter(|n| *n <= 1024 * 1024)
                .ok_or_else(|| std::io::Error::other("source report limit exceeded"))?;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(Budget(0), report)
        .map_err(|_| Error::Invalid("source report limit exceeded".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(name: &str, text: &str) -> Fetched {
        Fetched {
            observed_at: "2026-12-16T00:00:00Z".into(),
            source: name.into(),
            text: Ok(text.into()),
        }
    }

    #[test]
    fn negation_is_only_lexical() {
        let r = compare("`crate` is archived", &[src("a", "crate is not archived")]);
        let v = serde_json::to_value(r).unwrap();
        assert_eq!(v["outcome"], "all-terms-present");
        assert_eq!(v["schema_version"], 1);
        assert_eq!(v["semantic_assessment"]["status"], "not-assessed");
        assert!(v["semantic_assessment"]["identity"].is_null());
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn bounded_files_reject_corrupt_overflow_and_scope_escape() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("source");
        std::fs::write(&path, b"abcd").unwrap();
        assert_eq!(
            read_bounded(d.path(), Path::new("source"), 4).unwrap(),
            "abcd"
        );
        assert!(
            read_bounded(d.path(), Path::new("source"), 3)
                .unwrap_err()
                .contains("limit")
        );
        assert!(read_bounded(d.path(), Path::new("../source"), 4).is_err());
        assert!(read_bounded(d.path(), Path::new("/etc/passwd"), 4).is_err());
        assert!(read_bounded(d.path(), Path::new("."), 4).is_err());
        std::fs::write(&path, [0]).unwrap();
        assert!(
            read_bounded(d.path(), Path::new("source"), 4)
                .unwrap_err()
                .contains("binary")
        );
        std::fs::write(&path, [0xff]).unwrap();
        assert!(
            read_bounded(d.path(), Path::new("source"), 4)
                .unwrap_err()
                .contains("UTF-8")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_directories_and_fifos_are_rejected_without_blocking() {
        use std::os::unix::fs::symlink;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("file"), "x").unwrap();
        symlink("file", d.path().join("link")).unwrap();
        symlink(d.path(), d.path().join("dirlink")).unwrap();
        std::fs::create_dir(d.path().join("dir")).unwrap();
        assert!(
            std::process::Command::new("mkfifo")
                .arg(d.path().join("fifo"))
                .status()
                .unwrap()
                .success()
        );
        for name in ["link", "dirlink/file", "dir", "fifo"] {
            assert!(
                read_bounded(d.path(), Path::new(name), 100).is_err(),
                "{name}"
            );
        }
    }

    #[test]
    fn observation_digest_tracks_bytes_and_unknowns() {
        let a = compare("`crate`", &[src("a", "crate")]);
        let b = compare("`crate`", &[src("a", "crate changed")]);
        assert_ne!(a.sources[0].digest, b.sources[0].digest);
        assert_eq!(a.claim_digest, digest(b"`crate`"));
        assert_eq!(
            a.sources[0].digest.as_deref(),
            Some(digest(b"crate").as_str())
        );
        assert!(a.sources[0].version.is_none());
        assert!(a.sources[0].unavailable_reason.is_none());
        assert!(a.sources[0].observed_at.ends_with('Z'));
        let unavailable = compare(
            "`crate`",
            &[Fetched {
                observed_at: "2026-12-16T00:00:00Z".into(),
                source: "a".into(),
                text: Err("unavailable".into()),
            }],
        );
        assert!(unavailable.sources[0].digest.is_none());
        assert_eq!(
            unavailable.sources[0].unavailable_reason.as_deref(),
            Some("unavailable")
        );
    }

    #[cfg(unix)]
    #[test]
    fn fetch_deadline_kills_and_reaps_helper() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let tool = d.path().join("curl");
        std::fs::write(&tool, "#!/bin/sh\nsleep 5\n").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let start = std::time::Instant::now();
        let error = fetch_url_using(
            "https://fixture.invalid",
            &tool,
            std::time::Duration::from_millis(50),
        )
        .unwrap_err();
        assert!(error.contains("timed out"));
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn input_counts_and_claim_bytes_are_bounded() {
        let d = tempfile::tempdir().unwrap();
        assert!(verify_at(d.path(), &"x".repeat(1024 * 1024 + 1), &["a".into()]).is_err());
        assert!(verify_at(d.path(), "`x`", &vec!["a".into(); 9]).is_err());
        let claim = (0..257)
            .map(|i| format!("`term{i}`"))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(verify_at(d.path(), &claim, &["a".into()]).is_err());
        assert!(verify_at(d.path(), &format!("`{}`", "x".repeat(4097)), &["a".into()]).is_err());
    }

    #[test]
    fn terms_are_the_checkable_parts_of_a_claim() {
        let t = terms(
            "`tiberius` is unmaintained and archived, citing RUSTSEC-2020-0010 (0.3.x only), 12% of crates; see \"last push\" in docs/spike.md",
        );
        assert_eq!(
            t,
            [
                "tiberius",
                "RUSTSEC-2020-0010",
                "0.3",
                "12%",
                "last push",
                "docs/spike.md"
            ]
        );
    }

    #[test]
    fn a_claim_whose_terms_all_appear_has_lexical_excerpts() {
        let r = compare(
            "RUSTSEC-2020-0010 covers 0.3 only",
            &[src(
                "a.md",
                "Advisory RUSTSEC-2020-0010 affects versions 0.3 and earlier only.",
            )],
        );
        assert_eq!(r.outcome, Outcome::AllTermsPresent);
        assert!(r.terms[0].found_in[0].excerpt.contains("affects versions"));
    }

    #[test]
    fn missing_terms_have_explicit_lexical_outcomes() {
        let s = [src("a.md", "tiberius was last pushed in 2026-09-25")];
        let r = compare("`tiberius` repository is archived since 2021", &s);
        assert_eq!(r.outcome, Outcome::SomeTermsPresent);
        assert!(
            r.terms
                .iter()
                .any(|t| t.term == "2021" && t.found_in.is_empty())
        );
        let r = compare("`mysql` crate 9.9", &s);
        assert_eq!(r.outcome, Outcome::NoTermsPresent);
    }

    #[test]
    fn numbers_match_whole_only() {
        let s = [src("a", "version 10.35 and 20.3x")];
        assert_eq!(compare("0.3", &s).outcome, Outcome::NoTermsPresent);
        assert_eq!(compare("10.35", &s).outcome, Outcome::AllTermsPresent);
        assert_eq!(
            compare("got 7.", &[src("a", "got 7.")]).outcome,
            Outcome::AllTermsPresent
        );
    }

    #[test]
    fn a_claim_without_terms_or_sources_cannot_be_compared() {
        assert_eq!(
            compare("it is fine", &[src("a", "x")]).outcome,
            Outcome::NoTerms
        );
        let bad = Fetched {
            observed_at: "2026-12-16T00:00:00Z".into(),
            source: "https://x".into(),
            text: Err("down".into()),
        };
        let r = compare("v1.2", &[bad]);
        assert_eq!(r.outcome, Outcome::Unavailable);
        assert_eq!(r.unreachable, ["https://x: down"]);
        assert!(verify("v1.2", &[]).is_err());
    }

    #[test]
    fn a_missing_file_is_unreachable_not_an_error() {
        let r = verify("v1.2", &["/no/such/file".into()]).unwrap();
        assert_eq!(r.outcome, Outcome::Unavailable);
        assert_eq!(r.unreachable.len(), 1);
    }
}

#[cfg(test)]
mod report_bound_tests {
    use super::*;
    #[test]
    fn oversized_source_identifiers_fail_before_fetching() {
        let error =
            verify_at(Path::new("/missing/root"), "`term`", &["x".repeat(4097)]).unwrap_err();
        assert!(error.to_string().contains("limit"));
        assert!(
            read_bounded(Path::new("/missing/root"), Path::new(&"x".repeat(4097)), 1)
                .unwrap_err()
                .contains("limit")
        );
    }
    #[test]
    fn repeated_hit_labels_cannot_expand_a_report_beyond_the_wire_bound() {
        let claim = (0..256)
            .map(|n| format!("`term-{n:03}`"))
            .collect::<Vec<_>>()
            .join(" ");
        let sources = (0..8)
            .map(|_| Fetched {
                observed_at: "2026-12-16T00:00:00Z".into(),
                source: "a".repeat(4096),
                text: Ok(claim.clone()),
            })
            .collect::<Vec<_>>();
        let report = compare(&claim, &sources);
        assert_eq!(report.outcome, Outcome::AllTermsPresent);
        assert!(check_report_size(&report).is_err());
        let report = compare(
            "`term`",
            &[Fetched {
                observed_at: "2026-12-16T00:00:00Z".into(),
                source: "a".into(),
                text: Ok("term".into()),
            }],
        );
        check_report_size(&report).unwrap();
    }
}

#[cfg(windows)]
#[path = "sources_windows.rs"]
mod windows;
