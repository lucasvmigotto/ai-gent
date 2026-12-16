use super::*;
#[test]
fn exact_binary_keys_and_duplicates() {
    let root = tempfile::tempdir().unwrap();
    let index = build(
        root.path(),
        vec![
            (vec![0, 255], vec![7]),
            (vec![0], vec![8]),
            (vec![0, 255], vec![7]),
        ],
        1,
    )
    .unwrap();
    assert_eq!(index.lookup(&[0, 255]).unwrap(), Some(vec![7]));
    assert_eq!(index.lookup(&[0]).unwrap(), Some(vec![8]));
    assert_eq!(index.lookup(&[1]).unwrap(), None);
}

#[test]
fn conflicts_and_caps_cleanup_only_owned_child() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("keep"), b"owner").unwrap();
    assert!(build(root.path(), vec![(vec![1], vec![2]), (vec![1], vec![3])], 1).is_err());
    assert!(build(root.path(), vec![(vec![0; KEY + 1], vec![])], 1).is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}
#[test]
fn generated_large_input() {
    let root = tempfile::tempdir().unwrap();
    let index = build(
        root.path(),
        (0u32..100_000)
            .rev()
            .map(|n| (n.to_be_bytes().to_vec(), n.to_le_bytes().to_vec())),
        4096,
    )
    .unwrap();
    assert_eq!(index.count, 100_000);
    assert_eq!(
        index.lookup(&99999u32.to_be_bytes()).unwrap(),
        Some(99999u32.to_le_bytes().to_vec())
    );
}
#[test]
fn corruption_is_never_a_successful_lookup() {
    use std::io::{Seek, SeekFrom, Write};
    for offset in [0, 4, 8, 12, 43] {
        let root = tempfile::tempdir().unwrap();
        let index = build(root.path(), vec![(vec![1, 2], vec![3, 4])], 1).unwrap();
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .open(index.dir.path().join(index.data.to_string()))
            .unwrap();
        f.seek(SeekFrom::Start(offset)).unwrap();
        f.write_all(&[255]).unwrap();
        assert!(index.lookup(&[1, 2]).is_err());
    }
    for offset in [0, 8, 16] {
        let root = tempfile::tempdir().unwrap();
        let index = build(root.path(), vec![(vec![1], vec![2])], 1).unwrap();
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .open(index.dir.path().join(usize::MAX.to_string()))
            .unwrap();
        f.seek(SeekFrom::Start(offset)).unwrap();
        f.write_all(&[255]).unwrap();
        assert!(index.lookup(&[1]).is_err());
    }
}

#[test]
fn run_bound_and_torn_files() {
    let root = tempfile::tempdir().unwrap();
    assert!(
        build(
            root.path(),
            (0u32..511).map(|n| (n.to_be_bytes().to_vec(), vec![])),
            1
        )
        .is_err()
    );
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    for table in [false, true] {
        let index = build(root.path(), vec![(vec![1], vec![2])], 1).unwrap();
        let name = if table { usize::MAX } else { index.data };
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(index.dir.path().join(name.to_string()))
            .unwrap();
        let len = file.metadata().unwrap().len();
        file.set_len(len - 1).unwrap();
        assert!(index.lookup(&[1]).is_err());
    }
}

#[test]
fn exact_scratch_reservations_include_merge_overlap_and_table() {
    let root = tempfile::tempdir().unwrap();
    let one = || vec![(vec![1], vec![2])];
    assert!(build_capped(root.path(), one(), 1, 97).is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    assert!(build_capped(root.path(), one(), 1, 98).is_ok());
    let two = || vec![(vec![1], vec![2]), (vec![3], vec![4])];
    assert!(build_capped(root.path(), two(), 1, 215).is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    assert!(build_capped(root.path(), two(), 1, 216).is_ok());
}

#[test]
fn record_io_errors_never_yield_entries() {
    use std::io::{self, Cursor, Write};
    struct ShortWriter {
        left: usize,
    }
    impl Write for ShortWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.left == 0 {
                return Err(io::Error::other("injected write failure"));
            }
            let len = self.left.min(bytes.len());
            self.left -= len;
            Ok(len)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let entry = (vec![1], vec![2]);
    for left in 0..42 {
        let mut budget = Budget {
            bytes: 0,
            limit: SCRATCH,
        };
        assert!(write_record(&mut ShortWriter { left }, &entry, &mut budget).is_err());
    }
    let mut bytes = Vec::new();
    write_record(
        &mut bytes,
        &entry,
        &mut Budget {
            bytes: 0,
            limit: SCRATCH,
        },
    )
    .unwrap();
    for end in 1..bytes.len() {
        assert!(read_record(&mut Cursor::new(&bytes[..end])).is_err());
    }
}

#[cfg(unix)]
#[test]
fn bounded_descriptors_in_isolated_process() {
    const CHILD: &str = "AI_GENT_INDEX_FD_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let root = tempfile::tempdir().unwrap();
        let index = build(
            root.path(),
            (0u32..200)
                .rev()
                .map(|n| (n.to_be_bytes().to_vec(), vec![1])),
            1,
        )
        .unwrap();
        assert_eq!(index.count, 200);
        assert_eq!(index.lookup(&100u32.to_be_bytes()).unwrap(), Some(vec![1]));
        return;
    }
    let status = std::process::Command::new("sh")
        .args(["-c", "ulimit -n 16; exec \"$1\" --exact usage::projection_index::tests::bounded_descriptors_in_isolated_process", "index-fd-test"])
        .arg(std::env::current_exe().unwrap())
        .env(CHILD, "1").status().unwrap();
    assert!(status.success());
}
