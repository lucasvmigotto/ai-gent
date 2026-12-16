//! Local typed working state is returned only after both supplied streams verify.
use super::super::{Result, identity::Ledger, journal, normalize::IngestRequest, observations};
use super::sources::{PrefixClaim, visit_source_bytes};
use std::{
    collections::BTreeSet,
    io::{self, Read},
};
use uuid::Uuid;

pub(super) fn replay<R: Read>(
    head: &[u8],
    manifest: &[u8],
    repository_id: Uuid,
    registrations: &[PrefixClaim],
    observations: &[PrefixClaim],
    open: impl FnMut(Uuid) -> io::Result<R>,
) -> Result<(Ledger, Vec<IngestRequest>)> {
    let mut ledger = Ledger::default();
    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    visit_source_bytes(
        head,
        manifest,
        repository_id,
        registrations,
        observations,
        open,
        |registration, line| {
            if registration {
                journal::apply_frame(&mut ledger, line)
            } else {
                observations::apply_frame(&mut records, &mut ids, &ledger, line)
            }
        },
    )?;
    observations::validate_records(&records)?;
    Ok((ledger, records))
}

#[cfg(test)]
mod tests {
    use super::super::{canonical, hash};
    use super::*;
    use serde_json::{Value, json};
    fn registration() -> serde_json::Value {
        serde_json::json!({
            "schema_version":1,"request_id":"10000000-0000-4000-8000-000000000001",
            "repository_id":"20000000-0000-4000-8000-000000000001","operation":"register",
            "payload":{"task":{"repository_id":"20000000-0000-4000-8000-000000000001",
            "feature_id":"046-task-usage-ledger","task_id":"T001"},"phase":"builder",
            "role":"builder","purpose":"implementation","configuration":{"agent_app":"codex",
            "agent_version":"fixture-1","config_digest":format!("sha256:{}","a".repeat(64))}}
        })
    }

    fn usage_request(registration: &Value, run: &Value, n: u32) -> Value {
        let mut identity = run["segments"][0]["configuration"].clone();
        identity["identity_quality"] = "unknown".into();
        json!({"schema_version":1,"request_id":format!("73000000-0000-4000-8000-{n:012}"),"repository_id":registration["repository_id"],"operation":"ingest", "payload":{
            "schema_version":1,"event_id":format!("74000000-0000-4000-8000-{n:012}"),"task":run["task"],
            "attempt_id":run["attempt_id"],"run_id":run["run_id"],"parent_run_id":run["parent_run_id"],"segment_id":run["segments"][0]["segment_id"],"phase":run["phase"],"sequence":n,
            "identity":identity,"source":{"adapter":"fixture","adapter_version":"1","namespace":"synthetic","request_id":format!("request-{n}"),"event_id":format!("event-{n}"),"scope":"turn_total","semantics":"inclusive-input-v1","reference":"evidence:fixture/usage","digest":format!("sha256:{}","b".repeat(64))},
            "raw_usage":{"input_tokens":1000,"output_tokens":200},"counters":{"input_total":1000,"cached_input":null,"cache_creation_input":null,"output_total":200,"reasoning_output":null},
            "quality":"complete","attribution":"exclusive","attestation":"local","contribution":"authoritative","supersedes":[],"extensions":{},"execution_scope":{"kind":"exclusive","beneficiaries":[run["task"].clone()]},
            "observed_at":"2026-11-18T00:00:00Z","occurred_at":null,"host_session_id":null
        }})
    }
    #[test]
    fn real_v1_frames_replay_and_reject_rehashed_semantic_corruption() {
        let root = tempfile::tempdir().unwrap();
        let feature = root.path().join("specs/046-task-usage-ledger");
        std::fs::create_dir_all(&feature).unwrap();
        std::fs::write(feature.join("tasks.md"), "- [ ] T001 Build\n").unwrap();
        let registration = registration();
        let response =
            crate::usage::execute(root.path(), "register", registration.to_string().as_bytes())
                .unwrap();
        let run = &response["result"];
        for n in 1..=2 {
            crate::usage::ingest(
                root.path(),
                usage_request(&registration, run, n).to_string().as_bytes(),
            )
            .unwrap();
        }
        let dir = root.path().join(".ai-gent/usage/journal");
        let regs = std::fs::read(dir.join("registrations.jsonl")).unwrap();
        let obs = std::fs::read(dir.join("observations.jsonl")).unwrap();
        let expected = journal::decode(&regs).unwrap();
        let expected_obs = observations::decode(&obs, &expected).unwrap();
        let partition = |bytes: &[u8]| {
            bytes
                .split_inclusive(|b| *b == b'\n')
                .map(Vec::from)
                .collect::<Vec<_>>()
        };
        let r = partition(&regs);
        let o = partition(&obs);
        let check = |r: Vec<Vec<u8>>, o: Vec<Vec<u8>>| {
            let mut objects = std::collections::BTreeMap::new();
            let mut stream = |lines: Vec<Vec<u8>>, offset: u128| {
                let mut closed = Vec::new();
                let count = lines.len();
                for (i, line) in lines.iter().enumerate().take(count.saturating_sub(1)) {
                    let id = Uuid::from_u128(offset + i as u128);
                    objects.insert(id, line.clone());
                    closed.push(json!({"object_id":id,"first_sequence":i+1,"last_sequence":i+1,"byte_length":line.len(),"frame_count":1,"raw_sha256":hash(line)}));
                }
                let id = Uuid::from_u128(offset + count as u128);
                let last = lines.last().cloned().unwrap_or_default();
                objects.insert(id, last.clone());
                json!({"sequence":count,"closed":closed,"active":{"object_id":id,"first_sequence":count.max(1),"committed_sequence":count,"committed_bytes":last.len(),"committed_raw_sha256":hash(&last)}})
            };
            let rs = stream(r, 10);
            let os = stream(o, 20);
            let repository_id =
                serde_json::from_value(registration["repository_id"].clone()).unwrap();
            let manifest=canonical(&json!({"storage_schema_version":2,"kind":"segmented_usage_journal","repository_id":repository_id,"generation":1,"predecessor_manifest_digest":null,"migration_id":null,"streams":{"registrations":rs,"observations":os}})).unwrap();
            let head=canonical(&json!({"storage_schema_version":2,"generation":1,"manifest_digest":hash(&manifest)})).unwrap();
            replay(&head, &manifest, repository_id, &[], &[], |id| {
                Ok(std::io::Cursor::new(objects[&id].clone()))
            })
        };
        let (actual, records) = check(r.clone(), o.clone()).unwrap();
        assert_eq!(actual.sequence, expected.sequence);
        assert_eq!(
            canonical(&records).unwrap(),
            canonical(&expected_obs).unwrap()
        );
        for (pointer, value) in [
            ("/request/payload/role", json!("reviewer")),
            ("/request/payload/task/repository_id", json!(Uuid::new_v4())),
        ] {
            let mut altered = r.clone();
            let mut frame: Value = serde_json::from_slice(&altered[0]).unwrap();
            *frame["payload"].pointer_mut(pointer).unwrap() = value;
            let payload = canonical(&frame["payload"]).unwrap();
            frame["payload_bytes"] = json!(payload.len());
            frame["checksum"] = json!(hash(&payload));
            altered[0] = serde_json::to_vec(&frame).unwrap();
            altered[0].push(b'\n');
            assert!(check(altered, o.clone()).is_err());
        }
        for (pointer, value) in [
            ("/payload/counters/cached_input", json!(1001)),
            ("/payload/counters/input_total", json!(-1)),
            ("/payload/parent_run_id", json!(Uuid::new_v4())),
            ("/request_id", registration["request_id"].clone()),
            ("/payload/unknown", json!(true)),
        ] {
            let mut altered = o.clone();
            let mut frame: Value = serde_json::from_slice(&altered[1]).unwrap();
            if pointer == "/payload/unknown" {
                frame["payload"]["payload"]["unknown"] = value;
            } else {
                *frame["payload"].pointer_mut(pointer).unwrap() = value;
            }
            let payload = canonical(&frame["payload"]).unwrap();
            frame["payload_bytes"] = json!(payload.len());
            frame["checksum"] = json!(hash(&payload));
            altered[1] = serde_json::to_vec(&frame).unwrap();
            altered[1].push(b'\n');
            assert!(check(r.clone(), altered).is_err());
        }
    }
}
