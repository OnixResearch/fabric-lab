use fabric_lab::{
    compare, fixture, payload_matches, simulate, validate, ArmResult, CacheEntry, Fault, Path,
    Policy, Scenario, Status,
};

fn conserved(s: &Scenario, a: &ArmResult) {
    let t = &a.totals;
    assert_eq!(t.planned, s.requests.len());
    assert_eq!(
        t.planned,
        t.validated + t.failed + t.unfinished_pending + t.unfinished_queued + t.unfinished_running
    );
    assert_eq!(a.requests.len(), s.requests.len());
    assert_eq!(t.link_bytes, a.requests.iter().map(|r| r.link_bytes).sum());
    assert_eq!(
        t.validated_bytes,
        a.requests.iter().map(|r| r.validated_bytes).sum()
    );
    let mut peak_queue = 0;
    let mut peak_active = 0;
    for tick in 0..=a.observation_end_tick {
        let queued = a
            .requests
            .iter()
            .filter(|r| {
                r.admitted_tick.is_some_and(|v| v <= tick)
                    && r.started_tick.is_none_or(|v| v > tick)
            })
            .count();
        let active = a
            .requests
            .iter()
            .filter(|r| {
                r.path == Some(Path::Link)
                    && r.started_tick.is_some_and(|v| v <= tick)
                    && r.finished_tick.is_none_or(|v| v > tick)
            })
            .count();
        assert!(queued <= s.queue_capacity);
        assert!(active <= 1);
        peak_queue = peak_queue.max(queued);
        peak_active = peak_active.max(active);
    }
    assert_eq!(peak_queue, a.peak_queue);
    assert_eq!(peak_active, a.peak_active);
    assert!(a.peak_link_bytes_per_tick <= s.link_bytes_per_tick);
    for (r, expected) in a.requests.iter().zip(&s.requests) {
        assert_eq!(&r.request, expected);
        assert!(r.link_bytes <= r.requested_bytes);
        if r.status == Status::Validated {
            assert_eq!(r.validated_bytes, r.requested_bytes);
        } else {
            assert_eq!(r.validated_bytes, 0);
        }
        if r.path == Some(Path::Local) || r.path == Some(Path::Cache) {
            assert_eq!(r.link_bytes, 0);
        }
        if let Some(start) = r.started_tick {
            assert!(start >= r.admitted_tick.unwrap());
            assert!(start < s.horizon_ticks);
        }
        if let Some(end) = r.finished_tick {
            assert!(end >= r.started_tick.unwrap());
            assert!(end <= s.horizon_ticks);
        }
    }
}

#[test]
fn matched_fixture_preserves_failures_and_separates_link_from_validated_bytes() {
    let s = fixture::shared_link();
    let results = compare(&s).unwrap();
    for a in &results {
        conserved(&s, a);
        assert_eq!(
            (a.totals.planned, a.totals.validated, a.totals.failed),
            (9, 6, 3)
        );
        assert_eq!(a.totals.requested_bytes, 51);
        assert_eq!(a.totals.validated_bytes, 36);
        assert_eq!(a.totals.local_bytes, 6);
        assert_eq!(a.all_validated_makespan_ticks, None);
    }
    assert_eq!(
        (
            results[0].totals.remote_attempts,
            results[0].totals.link_bytes,
            results[0].observation_end_tick
        ),
        (8, 40, 20)
    );
    assert_eq!(
        (
            results[1].totals.remote_attempts,
            results[1].totals.link_bytes,
            results[1].observation_end_tick
        ),
        (6, 28, 14)
    );
    assert_eq!(results[1].totals.cache_bytes, 12);
    assert_eq!(
        (
            results[0].totals.attempted_link_payload_bytes,
            results[1].totals.attempted_link_payload_bytes
        ),
        (45, 33)
    );
    for index in [5, 6, 7] {
        assert_eq!(
            results[0].requests[index].status,
            results[1].requests[index].status
        );
        assert_eq!(results[1].requests[index].path, Some(Path::Link));
    }
}

#[test]
fn payload_integrity_rejects_same_length_corruption_and_prefixes() {
    assert!(payload_matches(b"abc", b"abc"));
    assert!(!payload_matches(b"abc", b"abd"));
    assert!(!payload_matches(b"abc", b"ab"));
    let s = fixture::shared_link();
    let a = simulate(&s, Policy::VerifiedCache).unwrap();
    assert_eq!(a.requests[5].status, Status::Corrupt);
    assert_eq!(a.requests[6].status, Status::Truncated);
    assert_eq!(a.requests[7].status, Status::Interrupted);
    assert_eq!(
        (
            a.requests[5].link_bytes,
            a.requests[6].link_bytes,
            a.requests[7].link_bytes
        ),
        (4, 4, 2)
    );
}

#[test]
fn poisoned_cache_is_discarded_and_generations_and_destinations_do_not_alias() {
    let mut s = fixture::shared_link();
    s.initial_cache.push(CacheEntry {
        destination: "cpu-a".into(),
        artifact: s.artifacts[0].key.clone(),
        payload: b"WRONG!".to_vec(),
    });
    let a = simulate(&s, Policy::VerifiedCache).unwrap();
    conserved(&s, &a);
    assert_eq!(a.totals.invalid_cache_entries, 1);
    assert_eq!(a.requests[1].path, Some(Path::Link));
    assert_eq!(a.requests[2].path, Some(Path::Cache));
    assert_eq!(a.requests[3].path, Some(Path::Link));
    assert_eq!(a.requests[4].path, Some(Path::Link));
}

#[test]
fn failed_transfer_never_populates_cache() {
    let mut s = fixture::shared_link();
    let mut follow = s.requests[5].clone();
    follow.id = "clean-after-corruption".into();
    follow.fault = Fault::None;
    follow.cache_allowed = true;
    s.requests = vec![s.requests[5].clone(), follow];
    let a = simulate(&s, Policy::VerifiedCache).unwrap();
    conserved(&s, &a);
    assert_eq!(a.requests[0].status, Status::Corrupt);
    assert_eq!(a.requests[1].status, Status::Validated);
    assert_eq!(a.requests[1].path, Some(Path::Link));
    assert_eq!(a.totals.cache_bytes, 0);
}

#[test]
fn horizon_keeps_all_phases_and_counts_completion_exactly_at_boundary() {
    let mut s = fixture::shared_link();
    s.horizon_ticks = 2;
    for a in compare(&s).unwrap() {
        conserved(&s, &a);
        let t = a.totals;
        assert_eq!(
            (
                t.validated,
                t.unfinished_pending,
                t.unfinished_queued,
                t.unfinished_running
            ),
            (1, 5, 2, 1)
        );
        assert_eq!(t.link_bytes, 4);
    }
    s.horizon_ticks = 3;
    let a = simulate(&s, Policy::VerifiedCache).unwrap();
    conserved(&s, &a);
    assert_eq!(
        (
            a.totals.validated,
            a.totals.unfinished_queued,
            a.totals.unfinished_running
        ),
        (2, 2, 0)
    );
    assert_eq!(a.requests[2].started_tick, None);
}

#[test]
fn zero_queue_staggered_arrivals_and_zero_byte_interruption_remain_bounded() {
    let mut s = fixture::shared_link();
    s.queue_capacity = 0;
    s.requests = vec![s.requests[1].clone(), s.requests[2].clone()];
    s.requests[0].arrival_tick = 3;
    s.requests[1].arrival_tick = 6;
    s.horizon_ticks = 6;
    for a in compare(&s).unwrap() {
        conserved(&s, &a);
        assert_eq!(a.peak_queue, 0);
        assert_eq!(a.totals.validated, 1);
        assert_eq!(a.totals.unfinished_pending, 1);
    }
    s = fixture::shared_link();
    s.requests = vec![s.requests[7].clone()];
    s.requests[0].fault = Fault::Interrupt { after_bytes: 0 };
    let a = simulate(&s, Policy::Direct).unwrap();
    assert_eq!(a.totals.link_bytes, 0);
    assert_eq!(a.totals.failed, 1);
    assert_eq!(a.observation_end_tick, 1);
}

#[test]
fn repeatability_and_all_validated_makespan_are_explicit() {
    let mut s = fixture::shared_link();
    s.requests.retain(|r| r.fault == Fault::None);
    let first = compare(&s).unwrap();
    assert_eq!(first, compare(&s).unwrap());
    for a in first {
        conserved(&s, &a);
        assert_eq!(a.totals.failed, 0);
        assert_eq!(a.all_validated_makespan_ticks, Some(a.observation_end_tick));
    }
}

#[test]
fn malformed_or_ambiguous_inputs_fail_before_simulation() {
    let s = fixture::shared_link();
    let mut bad = s.clone();
    bad.requests[5].cache_allowed = true;
    assert!(compare(&bad).is_err());
    bad = s.clone();
    bad.requests[1].id = bad.requests[0].id.clone();
    assert!(validate(&bad).is_err());
    bad = s.clone();
    bad.artifacts.push(bad.artifacts[0].clone());
    assert!(validate(&bad).is_err());
    bad = s.clone();
    bad.link_bytes_per_tick = 0;
    assert!(validate(&bad).is_err());
    bad = s.clone();
    bad.queue_capacity = 65;
    assert!(validate(&bad).is_err());
    bad = s.clone();
    bad.requests[7].fault = Fault::Interrupt { after_bytes: 6 };
    assert!(validate(&bad).is_err());
    bad = s.clone();
    bad.requests[0].arrival_tick = 65;
    assert!(validate(&bad).is_err());
    bad = s;
    bad.artifacts[0].payload.clear();
    assert!(validate(&bad).is_err());
}
