//! Spec 054 US1: lexical evidence never certifies semantic support.
use serde_json::Value;
use std::path::Path;
use std::process::Command;

fn verify(root: &Path, args: &[&str]) -> (i32, Value) {
    let out = Command::new(assert_cmd::cargo::cargo_bin("ai-gent"))
        .current_dir(root)
        .args(["--json", "delegate", "verify-sources"])
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        serde_json::from_slice(&out.stdout).unwrap(),
    )
}

#[cfg(any(unix, windows))]
#[test]
fn lexical_negation_and_source_bounds() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("source"), "crate is not archived").unwrap();
    let (code, v) = verify(
        d.path(),
        &["--claim", "`crate` is archived", "--source", "source"],
    );
    assert_eq!(code, 0);
    let r = &v["data"];
    assert_eq!(r["schema_version"], 1);
    assert_eq!(r["outcome"], "all-terms-present");
    assert_eq!(r["semantic_assessment"]["status"], "not-assessed");
    assert!(r["semantic_assessment"]["identity"].is_null());
    assert!(r["sources"][0]["version"].is_null());
    assert!(
        r["sources"][0]["digest"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    assert!(!d.path().join(".ai-gent").exists());
    for source in ["../source", "/etc/passwd"] {
        let (code, v) = verify(d.path(), &["--claim", "`crate`", "--source", source]);
        assert_eq!(code, 4);
        assert_eq!(v["data"]["outcome"], "unavailable");
        assert!(v["data"]["sources"][0]["digest"].is_null());
    }
    std::fs::write(d.path().join("source"), [0xff]).unwrap();
    let (_, v) = verify(d.path(), &["--claim", "`crate`", "--source", "source"]);
    assert_eq!(v["data"]["outcome"], "unavailable");
    assert!(
        v["data"]["sources"][0]["unavailable_reason"]
            .as_str()
            .unwrap()
            .contains("UTF-8")
    );
}

#[cfg(any(unix, windows))]
#[test]
fn lexical_replay_and_changed_source_are_observations_only() {
    let d = tempfile::tempdir().unwrap();
    let source = d.path().join("source");
    std::fs::write(&source, "crate").unwrap();
    let args = ["--claim", "`crate`", "--source", "source"];
    let (_, first) = verify(d.path(), &args);
    let (_, replay) = verify(d.path(), &args);
    assert_eq!(
        first["data"]["claim_digest"],
        replay["data"]["claim_digest"]
    );
    assert_eq!(
        first["data"]["sources"][0]["digest"],
        replay["data"]["sources"][0]["digest"]
    );
    std::fs::write(&source, "crate changed").unwrap();
    let (_, changed) = verify(d.path(), &args);
    assert_ne!(
        first["data"]["sources"][0]["digest"],
        changed["data"]["sources"][0]["digest"]
    );
    std::fs::File::create(&source)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    let (code, oversized) = verify(d.path(), &args);
    assert_eq!(code, 4);
    assert_eq!(oversized["data"]["outcome"], "unavailable");
    assert!(oversized["data"]["sources"][0]["digest"].is_null());
    std::fs::File::create(d.path().join("claim"))
        .unwrap()
        .set_len(1024 * 1024 + 1)
        .unwrap();
    let (code, _) = verify(d.path(), &["--claim-file", "claim", "--source", "source"]);
    assert_eq!(code, 1);
    assert!(!d.path().join(".ai-gent").exists());
}

#[cfg(unix)]
#[test]
fn fake_http_fetch_bounds_and_errors_are_sanitized() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let tool = d.path().join("curl");
    for script in [
        "#!/bin/sh\nhead -c 8388609 /dev/zero\n",
        "#!/bin/sh\necho 'private-host-secret' >&2\nexit 22\n",
        "#!/bin/sh\nprintf '\\377'\n",
    ] {
        std::fs::write(&tool, script).unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let out = Command::new(assert_cmd::cargo::cargo_bin("ai-gent"))
            .current_dir(d.path())
            .env("PATH", format!("{}:/usr/bin:/bin", d.path().display()))
            .args([
                "--json",
                "delegate",
                "verify-sources",
                "--claim",
                "`crate`",
                "--source",
                "https://fixture.invalid/source",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(4));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["data"]["outcome"], "unavailable");
        assert!(v["data"]["sources"][0]["digest"].is_null());
        assert!(!String::from_utf8_lossy(&out.stdout).contains("private-host-secret"));
    }
}

#[cfg(not(any(unix, windows)))]
#[test]
fn local_sources_report_explicit_platform_capability_limit() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("source"), "crate").unwrap();
    let (code, v) = verify(d.path(), &["--claim", "`crate`", "--source", "source"]);
    assert_eq!(code, 4);
    assert_eq!(v["data"]["outcome"], "unavailable");
    assert!(
        v["data"]["sources"][0]["unavailable_reason"]
            .as_str()
            .unwrap()
            .contains("unsupported")
    );
}

#[cfg(any(unix, windows))]
#[test]
fn relative_root_accepts_an_absolute_source_below_it() {
    let directory = tempfile::tempdir().unwrap();
    // Match the physical cwd the child observes, including macOS /private/var.
    let physical = std::fs::canonicalize(directory.path()).unwrap();
    let root = physical.join("selected");
    std::fs::create_dir(&root).unwrap();
    let source = root.join("source");
    std::fs::write(&source, "crate").unwrap();
    let (code, value) = verify(
        directory.path(),
        &[
            "--root",
            "selected",
            "--claim",
            "`crate`",
            "--source",
            source.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 0, "{value}");
    assert_eq!(value["data"]["outcome"], "all-terms-present");
}

#[cfg(unix)]
#[test]
fn absolute_source_aliases_are_explicitly_unavailable() {
    let directory = tempfile::tempdir().unwrap();
    let physical = std::fs::canonicalize(directory.path()).unwrap();
    let root = physical.join("selected");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("source"), "crate").unwrap();
    let alias = directory.path().join("alias");
    std::os::unix::fs::symlink(&physical, &alias).unwrap();
    let source = alias.join("selected/source");
    let (code, value) = verify(
        &alias,
        &[
            "--root",
            "selected",
            "--claim",
            "`crate`",
            "--source",
            source.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 4, "{value}");
    assert_eq!(value["data"]["outcome"], "unavailable");
    assert!(value["data"]["sources"][0]["digest"].is_null());
}
