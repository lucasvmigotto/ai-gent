use super::*;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

#[test]
fn handles_pin_directories_and_reject_unsafe_entries() {
    let root = tempfile::tempdir().unwrap();
    let repo = File::open(root.path()).unwrap();
    let path = root.path().join("private");
    fs::create_dir(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    let pinned = open_directory(&repo, "private").unwrap();
    fs::rename(&path, root.path().join("saved")).unwrap();
    symlink("/", &path).unwrap();
    assert!(open_directory(&repo, "private").is_err());
    let leaf = root.path().join("saved/leaf");
    fs::write(&leaf, b"trusted").unwrap();
    fs::set_permissions(&leaf, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(read_metadata(&pinned, "leaf", 7).unwrap(), b"trusted");
    assert!(read_metadata(&pinned, "leaf", 6).is_err());
    fs::hard_link(&leaf, root.path().join("alias")).unwrap();
    assert!(open_file(&pinned, "leaf").is_err());
    fs::remove_file(root.path().join("alias")).unwrap();
    fs::set_permissions(&leaf, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(open_file(&pinned, "leaf").is_err());
    symlink(&leaf, root.path().join("saved/link")).unwrap();
    assert!(open_file(&pinned, "link").is_err());
    assert!(open_directory(&pinned, "leaf").is_err());
    assert!(open_file(&pinned, "missing").is_err());
    assert!(open_file(&repo, "saved").is_err());
    rustix::fs::mknodat(
        &pinned,
        "fifo",
        rustix::fs::FileType::Fifo,
        Mode::from_raw_mode(0o600),
        0,
    )
    .unwrap();
    assert!(open_file(&pinned, "fifo").is_err());
    assert!(verify_store(&repo, Uuid::from_u128(1), &[], &[]).is_err());
}

struct Store {
    root: tempfile::TempDir,
    journal: std::path::PathBuf,
    manifest: std::path::PathBuf,
    frame: Vec<u8>,
}
impl Store {
    fn new() -> Self {
        use super::super::{canonical, hash};
        use serde_json::json;
        let root = tempfile::tempdir().unwrap();
        let mut journal = root.path().to_path_buf();
        for name in [".ai-gent", "usage", "journal", "v2"] {
            journal.push(name);
            fs::create_dir(&journal).unwrap();
            fs::set_permissions(&journal, fs::Permissions::from_mode(0o700)).unwrap();
        }
        for name in ["manifests", "registrations", "observations"] {
            let p = journal.join(name);
            fs::create_dir(&p).unwrap();
            fs::set_permissions(p, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let payload = json!({"value":1});
        let bytes = canonical(&payload).unwrap();
        let frame = format!("{{\"schema_version\":1,\"sequence\":1,\"payload_bytes\":{},\"checksum\":\"{}\",\"payload\":{payload}}}\n", bytes.len(), hash(&bytes)).into_bytes();
        let stream = |n| json!({"sequence":1,"closed":[],"active":{"object_id":Uuid::from_u128(n),"first_sequence":1,"committed_sequence":1,"committed_bytes":frame.len(),"committed_raw_sha256":hash(&frame)}});
        let manifest_bytes = canonical(&json!({"storage_schema_version":2,"kind":"segmented_usage_journal","repository_id":Uuid::from_u128(1),"generation":1,"predecessor_manifest_digest":null,"migration_id":null,"streams":{"registrations":stream(2),"observations":stream(3)}})).unwrap();
        let digest = hash(&manifest_bytes);
        let manifest = journal
            .join("manifests")
            .join(format!("{}.json", &digest[7..]));
        Self::write(&manifest, &manifest_bytes);
        Self::write(
            &journal.join("HEAD.json"),
            &canonical(
                &json!({"storage_schema_version":2,"generation":1,"manifest_digest":digest}),
            )
            .unwrap(),
        );
        for (name, n) in [("registrations", 2), ("observations", 3)] {
            Self::write(
                &journal
                    .join(name)
                    .join(format!("{}.jsonl", Uuid::from_u128(n))),
                &frame,
            );
        }
        Self {
            root,
            journal,
            manifest,
            frame,
        }
    }
    fn write(path: &std::path::Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
    fn leaf(&self) -> std::path::PathBuf {
        self.journal
            .join("registrations")
            .join(format!("{}.jsonl", Uuid::from_u128(2)))
    }
    fn verify(&self) -> Result<()> {
        let claim = PrefixClaim {
            sequence: 1,
            raw_sha256: super::super::hash(&self.frame),
        };
        verify_store(
            &File::open(self.root.path()).unwrap(),
            Uuid::from_u128(1),
            std::slice::from_ref(&claim),
            std::slice::from_ref(&claim),
        )
    }
}

#[test]
fn real_store_verifies_both_streams_and_prefix_claims_and_detects_tampering() {
    let f = Store::new();
    f.verify().unwrap();
    Store::write(&f.leaf(), &vec![b'x'; f.frame.len()]);
    assert!(f.verify().is_err());
    let f = Store::new();
    Store::write(&f.manifest, b"{}");
    assert!(f.verify().is_err());
}

#[test]
fn real_store_rejects_symlinks_at_metadata_objects_and_ancestors() {
    for kind in 0..4 {
        let f = Store::new();
        let path = match kind {
            0 => f.journal.join("HEAD.json"),
            1 => f.manifest.clone(),
            2 => f.leaf(),
            _ => f.root.path().join(".ai-gent"),
        };
        let saved = path.with_extension("saved");
        fs::rename(&path, &saved).unwrap();
        assert!(f.verify().is_err());
        symlink(&saved, &path).unwrap();
        assert!(f.verify().is_err());
    }
}

#[test]
fn real_store_bounds_and_stream_routing_and_missing_directories() {
    let f = Store::new();
    Store::write(&f.journal.join("HEAD.json"), &vec![b' '; MAX_HEAD + 1]);
    assert!(f.verify().is_err());
    let f = Store::new();
    Store::write(&f.manifest, &vec![b' '; MAX_MANIFEST + 1]);
    assert!(f.verify().is_err());
    let f = Store::new();
    fs::rename(
        f.leaf(),
        f.journal
            .join("observations")
            .join(f.leaf().file_name().unwrap()),
    )
    .unwrap();
    assert!(f.verify().is_err());
    for name in ["manifests", "registrations", "observations"] {
        let f = Store::new();
        fs::rename(f.journal.join(name), f.journal.join("missing")).unwrap();
        assert!(f.verify().is_err());
    }
}
