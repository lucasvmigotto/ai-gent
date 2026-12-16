use super::*;
use serde_json::json;
use std::cell::Cell;
use std::io::Cursor;
use std::rc::Rc;

fn id(number: u128) -> Uuid {
    Uuid::from_u128(number)
}
fn frame(sequence: u64) -> Vec<u8> {
    let payload = json!({"label":"α", "value": sequence});
    let normalized = canonical(&payload).unwrap();
    // Noncanonical envelope order/whitespace stays inside raw receipt digests.
    format!("{{ \"payload\" : {payload}, \"checksum\" : \"{}\", \"payload_bytes\" : {}, \"sequence\" : {sequence}, \"schema_version\" : 1 }}\n", hash(&normalized), normalized.len()).into_bytes()
}
fn join(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}
struct Fixture {
    metadata: Value,
    objects: BTreeMap<Uuid, Vec<u8>>,
}
impl Fixture {
    fn new() -> Self {
        let objects = BTreeMap::from([
            (id(10), join(&[&frame(1), &frame(2)])),
            (id(11), frame(3)),
            (id(12), join(&[&frame(4), &frame(5)])),
            (id(20), frame(1)),
        ]);
        let closed = |number, first, last| {
            let bytes = &objects[&id(number)];
            json!({"object_id":id(number),"first_sequence":first,"last_sequence":last,"byte_length":bytes.len(),"raw_sha256":hash(bytes),"frame_count":last-first+1})
        };
        let active = |number, first, last| {
            let bytes = &objects[&id(number)];
            json!({"object_id":id(number),"first_sequence":first,"committed_sequence":last,"committed_bytes":bytes.len(),"committed_raw_sha256":hash(bytes)})
        };
        let metadata = json!({"storage_schema_version":2,"kind":"segmented_usage_journal","repository_id":id(1),"generation":1,"predecessor_manifest_digest":null,"migration_id":null,"streams":{"registrations":{"sequence":5,"closed":[closed(10,1,2),closed(11,3,3)],"active":active(12,4,5)},"observations":{"sequence":1,"closed":[],"active":active(20,1,1)}}});
        Self { metadata, objects }
    }
    fn wire(&self) -> (Vec<u8>, Vec<u8>) {
        let manifest = canonical(&self.metadata).unwrap();
        let head = canonical(
            &json!({"storage_schema_version":2,"generation":1,"manifest_digest":hash(&manifest)}),
        )
        .unwrap();
        (head, manifest)
    }
    fn verify(&self, registrations: &[PrefixClaim], observations: &[PrefixClaim]) -> Result<()> {
        let (head, manifest) = self.wire();
        verify_source_bytes(
            &head,
            &manifest,
            id(1),
            registrations,
            observations,
            |key| {
                self.objects
                    .get(&key)
                    .cloned()
                    .map(Cursor::new)
                    .ok_or_else(|| io::ErrorKind::NotFound.into())
            },
        )
    }
    fn rebind(&mut self, key: Uuid) {
        let bytes = &self.objects[&key];
        for name in ["registrations", "observations"] {
            let stream = &mut self.metadata["streams"][name];
            for object in stream["closed"].as_array_mut().unwrap() {
                if object["object_id"] == json!(key) {
                    object["byte_length"] = json!(bytes.len());
                    object["raw_sha256"] = json!(hash(bytes));
                    return;
                }
            }
            if stream["active"]["object_id"] == json!(key) {
                stream["active"]["committed_bytes"] = json!(bytes.len());
                stream["active"]["committed_raw_sha256"] = json!(hash(bytes));
                return;
            }
        }
        panic!("fixture object missing");
    }
}
fn claim(sequence: u64, bytes: &[u8]) -> PrefixClaim {
    PrefixClaim {
        sequence,
        raw_sha256: hash(bytes),
    }
}

#[test]
fn literal_prefixes_cross_segments_and_cover_mid_active_zero_and_duplicates() {
    let fixture = Fixture::new();
    let prefix3 = join(&[&fixture.objects[&id(10)], &fixture.objects[&id(11)]]);
    let prefix4 = join(&[&prefix3, &frame(4)]);
    let prefix5 = join(&[&prefix4, &frame(5)]);
    fixture
        .verify(
            &[
                claim(5, &prefix5),
                claim(0, b""),
                claim(3, &prefix3),
                claim(1, &frame(1)),
                claim(2, &fixture.objects[&id(10)]),
                claim(4, &prefix4),
                claim(3, &prefix3),
            ],
            &[claim(1, &frame(1)), claim(0, b"")],
        )
        .unwrap();
    let digest_strings = join(&[
        hash(&fixture.objects[&id(10)]).as_bytes(),
        hash(&fixture.objects[&id(11)]).as_bytes(),
    ]);
    assert_ne!(hash(&prefix3), hash(&digest_strings));
    assert_eq!(
        fixture
            .verify(&[claim(3, &digest_strings)], &[])
            .unwrap_err()
            .code,
        "evidence_corrupt"
    );
}
#[test]
fn bad_claim_inventories_are_rejected_before_opening_sources() {
    let fixture = Fixture::new();
    let (head, manifest) = fixture.wire();
    for input in [
        vec![claim(6, b"late")],
        vec![claim(0, b"wrong")],
        vec![claim(1, &frame(1)), claim(1, b"contradictory")],
        vec![PrefixClaim {
            sequence: 1,
            raw_sha256: "sha256:BAD".into(),
        }],
    ] {
        let mut opened = false;
        let error = verify_source_bytes(&head, &manifest, id(1), &input, &[], |_| {
            opened = true;
            Ok(Cursor::new(Vec::<u8>::new()))
        })
        .unwrap_err();
        assert_eq!(error.code, "evidence_corrupt");
        assert!(!opened);
    }
    let too_many = (0..=MAX_CLAIMS).map(|_| claim(0, b"")).collect::<Vec<_>>();
    let mut opened = false;
    assert_eq!(
        verify_source_bytes(&head, &manifest, id(1), &too_many, &[], |_| {
            opened = true;
            Ok(Cursor::new(Vec::<u8>::new()))
        })
        .unwrap_err()
        .code,
        "limit_exceeded"
    );
    assert!(!opened);
    assert_eq!(
        verify_source_bytes(&head, &manifest, id(1), &[], &too_many, |_| Ok(
            Cursor::new(Vec::<u8>::new())
        ))
        .unwrap_err()
        .code,
        "limit_exceeded"
    );
    fixture
        .verify(&too_many[..MAX_CLAIMS], &too_many[..MAX_CLAIMS])
        .unwrap();
}
#[test]
fn empty_active_is_read_and_bound_to_empty_bytes() {
    let mut fixture = Fixture::new();
    fixture.objects.insert(id(20), vec![]);
    fixture.metadata["streams"]["observations"]["sequence"] = json!(0);
    fixture.metadata["streams"]["observations"]["active"]["committed_sequence"] = json!(0);
    fixture.rebind(id(20));
    fixture.verify(&[], &[claim(0, b"")]).unwrap();
    fixture.objects.get_mut(&id(20)).unwrap().push(b'\n');
    assert_eq!(
        fixture.verify(&[], &[]).unwrap_err().code,
        "evidence_corrupt"
    );
}
#[test]
fn same_length_tamper_is_rejected_without_a_prefix_claim() {
    let mut fixture = Fixture::new();
    let bytes = fixture.objects.get_mut(&id(12)).unwrap();
    let position = bytes.iter().position(|byte| *byte == b'4').unwrap();
    bytes[position] = b'9';
    assert_eq!(
        fixture.verify(&[], &[]).unwrap_err().code,
        "evidence_corrupt"
    );
}
#[test]
fn extra_closed_and_uncommitted_active_suffixes_are_never_ignored() {
    for key in [id(10), id(12)] {
        for suffix in [b"x".to_vec(), b"\n".to_vec(), frame(6)] {
            let mut fixture = Fixture::new();
            fixture.objects.get_mut(&key).unwrap().extend(suffix);
            assert_eq!(
                fixture.verify(&[], &[]).unwrap_err().code,
                "evidence_corrupt"
            );
        }
    }
}
#[test]
fn missing_short_and_torn_sources_fail_instead_of_becoming_empty() {
    for key in [id(10), id(12), id(20)] {
        let mut fixture = Fixture::new();
        fixture.objects.remove(&key);
        assert_eq!(fixture.verify(&[], &[]).unwrap_err().code, "io_failure");
        let mut fixture = Fixture::new();
        fixture.objects.get_mut(&key).unwrap().pop();
        assert_eq!(
            fixture.verify(&[], &[]).unwrap_err().code,
            "evidence_corrupt"
        );
        let mut fixture = Fixture::new();
        fixture.objects.insert(key, vec![]);
        assert_eq!(
            fixture.verify(&[], &[]).unwrap_err().code,
            "evidence_corrupt"
        );
    }
}
#[test]
fn correct_raw_hash_does_not_hide_invalid_envelopes_or_payload_checksums() {
    for (field, bad) in [
        ("schema_version", json!(2)),
        ("sequence", json!(9)),
        ("payload_bytes", json!(1)),
        ("checksum", json!(hash(b"wrong"))),
        ("unexpected", json!(true)),
    ] {
        let mut fixture = Fixture::new();
        let mut envelope: Value = serde_json::from_slice(&frame(3)).unwrap();
        envelope[field] = bad;
        let mut bytes = canonical(&envelope).unwrap();
        bytes.push(b'\n');
        fixture.objects.insert(id(11), bytes);
        fixture.rebind(id(11));
        assert_eq!(
            fixture.verify(&[], &[]).unwrap_err().code,
            "evidence_corrupt"
        );
    }
}
#[test]
fn object_frame_counts_are_checked_even_with_rebound_digests() {
    let mut fixture = Fixture::new();
    fixture.objects.insert(id(10), frame(1));
    fixture.rebind(id(10));
    assert_eq!(
        fixture.verify(&[], &[]).unwrap_err().code,
        "evidence_corrupt"
    );
}
#[test]
fn early_claims_do_not_skip_later_object_or_second_stream_validation() {
    for key in [id(12), id(20)] {
        let mut fixture = Fixture::new();
        fixture.objects.get_mut(&key).unwrap().pop();
        assert_eq!(
            fixture
                .verify(&[claim(1, &frame(1))], &[])
                .unwrap_err()
                .code,
            "evidence_corrupt"
        );
    }
}
struct FailingRead;
impl Read for FailingRead {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("private source path"))
    }
}
#[test]
fn opener_and_reader_errors_are_sanitized() {
    let fixture = Fixture::new();
    let (head, manifest) = fixture.wire();
    let error = verify_source_bytes::<Cursor<Vec<u8>>>(&head, &manifest, id(1), &[], &[], |_| {
        Err(io::Error::other("private source path"))
    })
    .unwrap_err();
    assert_eq!(error.code, "io_failure");
    assert!(!error.to_string().contains("private"));
    let error =
        verify_source_bytes(&head, &manifest, id(1), &[], &[], |_| Ok(FailingRead)).unwrap_err();
    assert_eq!(error.code, "io_failure");
    assert!(!error.to_string().contains("private"));
}
struct CountedRepeat {
    bytes: Rc<Cell<usize>>,
}
impl Read for CountedRepeat {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        bytes.fill(b'x');
        self.bytes.set(self.bytes.get() + bytes.len());
        Ok(bytes.len())
    }
}
#[test]
fn generated_oversized_source_has_bounded_actual_read_consumption() {
    let mut fixture = Fixture::new();
    fixture.metadata["streams"]["registrations"]["closed"][0]["byte_length"] =
        json!(super::super::MAX_SEGMENT);
    let (head, manifest) = fixture.wire();
    let count = Rc::new(Cell::new(0));
    let error = verify_source_bytes(&head, &manifest, id(1), &[], &[], |_| {
        Ok(CountedRepeat {
            bytes: Rc::clone(&count),
        })
    })
    .unwrap_err();
    assert_eq!(error.code, "limit_exceeded");
    assert!(count.get() <= super::super::super::MAX_RECORD + BUFFER);
    fixture.metadata["streams"]["registrations"]["closed"][0]["byte_length"] = json!(100);
    let (head, manifest) = fixture.wire();
    count.set(0);
    assert_eq!(
        verify_source_bytes(&head, &manifest, id(1), &[], &[], |_| Ok(CountedRepeat {
            bytes: Rc::clone(&count)
        }))
        .unwrap_err()
        .code,
        "evidence_corrupt"
    );
    assert_eq!(count.get(), 101);
}
#[test]
fn on_disk_segment_bytes_and_receipt_boundary_are_verified() {
    let fixture = Fixture::new();
    let directory = tempfile::tempdir().unwrap();
    for (key, bytes) in &fixture.objects {
        std::fs::write(directory.path().join(key.to_string()), bytes).unwrap();
    }
    let (head, manifest) = fixture.wire();
    let prefix = join(&[&fixture.objects[&id(10)], &fixture.objects[&id(11)]]);
    verify_source_bytes(&head, &manifest, id(1), &[claim(3, &prefix)], &[], |key| {
        std::fs::File::open(directory.path().join(key.to_string()))
    })
    .unwrap();
    std::fs::write(directory.path().join(id(20).to_string()), b"truncated").unwrap();
    assert_eq!(
        verify_source_bytes(&head, &manifest, id(1), &[claim(3, &prefix)], &[], |key| {
            std::fs::File::open(directory.path().join(key.to_string()))
        })
        .unwrap_err()
        .code,
        "evidence_corrupt"
    );
}

#[test]
fn whitespace_only_tamper_requires_rebinding_literal_object_hash() {
    for key in [id(10), id(12)] {
        let mut fixture = Fixture::new();
        let bytes = fixture.objects.get_mut(&key).unwrap();
        let offset = bytes.iter().position(|byte| *byte == b' ').unwrap();
        bytes[offset] = b'\t';
        assert_eq!(
            fixture.verify(&[], &[]).unwrap_err().code,
            "evidence_corrupt"
        );
        // Rebinding only raw length/hash makes the same valid envelopes pass.
        fixture.rebind(key);
        fixture.verify(&[], &[]).unwrap();
    }
}

struct Fragmented {
    input: Cursor<Vec<u8>>,
    interrupt: bool,
}
impl Read for Fragmented {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.interrupt = !self.interrupt;
        if self.interrupt {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let length = bytes.len().min(1);
        self.input.read(&mut bytes[..length])
    }
}
#[test]
fn one_byte_interrupted_reads_preserve_utf8_and_prefix_boundaries() {
    let fixture = Fixture::new();
    let (head, manifest) = fixture.wire();
    let prefix = join(&[
        &fixture.objects[&id(10)],
        &fixture.objects[&id(11)],
        &frame(4),
    ]);
    verify_source_bytes(&head, &manifest, id(1), &[claim(4, &prefix)], &[], |key| {
        Ok(Fragmented {
            input: Cursor::new(fixture.objects[&key].clone()),
            interrupt: false,
        })
    })
    .unwrap();
}
#[test]
fn rebound_cross_object_sequences_cannot_duplicate_or_skip_a_frame() {
    for sequence in [2, 4] {
        let mut fixture = Fixture::new();
        fixture.objects.insert(id(11), frame(sequence));
        fixture.rebind(id(11));
        assert_eq!(
            fixture.verify(&[], &[]).unwrap_err().code,
            "evidence_corrupt"
        );
    }
}
#[test]
fn invalid_second_stream_claims_prevent_opening_either_stream() {
    let fixture = Fixture::new();
    let (head, manifest) = fixture.wire();
    let opened = Cell::new(0);
    let error = verify_source_bytes(&head, &manifest, id(1), &[], &[claim(2, b"late")], |_| {
        opened.set(opened.get() + 1);
        Ok(Cursor::new(Vec::new()))
    })
    .unwrap_err();
    assert_eq!(error.code, "evidence_corrupt");
    assert_eq!(opened.get(), 0);
}

#[test]
fn typed_replay_rejects_hash_valid_generic_payload() {
    let fixture = Fixture::new();
    fixture.verify(&[], &[]).unwrap();
    let (head, manifest) = fixture.wire();
    assert!(
        super::super::replay::replay(&head, &manifest, id(1), &[], &[], |key| {
            Ok(Cursor::new(fixture.objects[&key].clone()))
        })
        .is_err()
    );
}
