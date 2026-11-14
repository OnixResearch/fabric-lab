//! Authored tiny payloads, node labels and fault outcomes; no host measurements.
use crate::{Artifact, ArtifactKey, Fault, Request, Scenario};

fn key(name: &str, generation: u32) -> ArtifactKey {
    ArtifactKey {
        name: name.into(),
        generation,
    }
}

pub fn shared_link() -> Scenario {
    let artifacts = vec![
        Artifact {
            key: key("weights", 1),
            payload: b"ABCDEF".to_vec(),
        },
        Artifact {
            key: key("weights", 2),
            payload: b"UVWXYZ".to_vec(),
        },
        Artifact {
            key: key("corrupt-case", 1),
            payload: b"GOOD".to_vec(),
        },
        Artifact {
            key: key("truncate-case", 1),
            payload: b"WHOLE".to_vec(),
        },
        Artifact {
            key: key("interrupt-case", 1),
            payload: b"RESUME".to_vec(),
        },
    ];
    let rows = [
        ("local", "origin", "origin", 0, Fault::None),
        ("first", "origin", "cpu-a", 0, Fault::None),
        ("repeat", "origin", "cpu-a", 0, Fault::None),
        (
            "other-destination",
            "origin",
            "accelerator-b",
            0,
            Fault::None,
        ),
        ("new-generation", "origin", "cpu-a", 1, Fault::None),
        ("corrupt", "origin", "cpu-a", 2, Fault::Corrupt),
        ("truncate", "origin", "cpu-a", 3, Fault::Truncate),
        (
            "interrupt",
            "origin",
            "cpu-a",
            4,
            Fault::Interrupt { after_bytes: 2 },
        ),
        ("repeat-late", "origin", "cpu-a", 0, Fault::None),
    ];
    let requests = rows
        .into_iter()
        .map(|(id, source, destination, index, fault)| Request {
            id: id.into(),
            source: source.into(),
            destination: destination.into(),
            artifact: artifacts[index].key.clone(),
            arrival_tick: 0,
            cache_allowed: fault == Fault::None,
            fault,
        })
        .collect();
    Scenario {
        id: "shared-link-v1".into(),
        link_bytes_per_tick: 2,
        queue_capacity: 2,
        horizon_ticks: 64,
        artifacts,
        requests,
        initial_cache: vec![],
    }
}
