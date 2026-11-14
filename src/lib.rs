//! Pure bounded transfer/cache experiment. No transport, clocks, I/O or hashing.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub mod fixture;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArtifactKey {
    pub name: String,
    pub generation: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub key: ArtifactKey,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    Corrupt,
    Truncate,
    Interrupt { after_bytes: usize },
}

impl Fault {
    pub fn name(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Corrupt => "corrupt",
            Self::Truncate => "truncate",
            Self::Interrupt { .. } => "interrupt",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    pub source: String,
    pub destination: String,
    pub artifact: ArtifactKey,
    pub arrival_tick: u64,
    pub cache_allowed: bool,
    pub fault: Fault,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheEntry {
    pub destination: String,
    pub artifact: ArtifactKey,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub id: String,
    pub link_bytes_per_tick: usize,
    pub queue_capacity: usize,
    pub horizon_ticks: u64,
    pub artifacts: Vec<Artifact>,
    pub requests: Vec<Request>,
    pub initial_cache: Vec<CacheEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Direct,
    VerifiedCache,
}

impl Policy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::VerifiedCache => "verified-cache",
        }
    }
    pub fn all() -> [Self; 2] {
        [Self::Direct, Self::VerifiedCache]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    Queued,
    Running,
    Validated,
    Corrupt,
    Truncated,
    Interrupted,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "unfinished-pending",
            Self::Queued => "unfinished-queued",
            Self::Running => "unfinished-running",
            Self::Validated => "validated",
            Self::Corrupt => "failed-corrupt",
            Self::Truncated => "failed-truncated",
            Self::Interrupted => "failed-interrupted",
        }
    }
    pub fn terminal(self) -> bool {
        matches!(
            self,
            Self::Validated | Self::Corrupt | Self::Truncated | Self::Interrupted
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    Local,
    Cache,
    Link,
}
impl Path {
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Cache => "cache",
            Self::Link => "link",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestResult {
    pub request: Request,
    pub requested_bytes: usize,
    pub status: Status,
    pub path: Option<Path>,
    pub admitted_tick: Option<u64>,
    pub started_tick: Option<u64>,
    pub finished_tick: Option<u64>,
    pub link_bytes: usize,
    pub validated_bytes: usize,
    pub invalid_cache_entries: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub planned: usize,
    pub validated: usize,
    pub failed: usize,
    pub unfinished_pending: usize,
    pub unfinished_queued: usize,
    pub unfinished_running: usize,
    pub remote_attempts: usize,
    pub requested_bytes: usize,
    pub attempted_link_payload_bytes: usize,
    pub link_bytes: usize,
    pub validated_bytes: usize,
    pub local_bytes: usize,
    pub cache_bytes: usize,
    pub invalid_cache_entries: usize,
    pub latency_sum_ticks: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmResult {
    pub policy: Policy,
    pub observation_end_tick: u64,
    pub all_validated_makespan_ticks: Option<u64>,
    pub peak_queue: usize,
    pub peak_active: usize,
    pub peak_link_bytes_per_tick: usize,
    pub totals: Totals,
    pub requests: Vec<RequestResult>,
}

fn bounded_name(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64
}

pub fn validate(s: &Scenario) -> Result<(), String> {
    if !bounded_name(&s.id)
        || s.link_bytes_per_tick == 0
        || s.link_bytes_per_tick > 64
        || s.queue_capacity > 64
        || s.horizon_ticks == 0
        || s.horizon_ticks > 1024
        || s.artifacts.is_empty()
        || s.artifacts.len() > 64
        || s.requests.is_empty()
        || s.requests.len() > 64
        || s.initial_cache.len() > 64
    {
        return Err("scenario requires bounded IDs, 1..=64 artifacts/requests, link rate 1..=64, queue 0..=64 and horizon 1..=1024".into());
    }
    let mut artifacts = BTreeMap::new();
    for a in &s.artifacts {
        if !bounded_name(&a.key.name)
            || a.payload.is_empty()
            || a.payload.len() > 64
            || artifacts.insert(&a.key, &a.payload).is_some()
        {
            return Err("artifact identities must be unique and payloads 1..=64 bytes".into());
        }
    }
    let mut ids = BTreeSet::new();
    for r in &s.requests {
        let Some(payload) = artifacts.get(&r.artifact) else {
            return Err("request artifact absent".into());
        };
        if !bounded_name(&r.id)
            || !bounded_name(&r.source)
            || !bounded_name(&r.destination)
            || !ids.insert(&r.id)
            || r.arrival_tick > s.horizon_ticks
        {
            return Err("request identity, endpoint or arrival invalid".into());
        }
        if r.fault != Fault::None && (r.cache_allowed || r.source == r.destination) {
            return Err(
                "fault-bearing requests must be remote and explicitly non-cacheable".into(),
            );
        }
        if let Fault::Interrupt { after_bytes } = r.fault {
            if after_bytes >= payload.len() {
                return Err("interruption must occur before full payload".into());
            }
        }
    }
    let mut cache_keys = BTreeSet::new();
    for entry in &s.initial_cache {
        if !bounded_name(&entry.destination)
            || !artifacts.contains_key(&entry.artifact)
            || entry.payload.len() > 64
            || !cache_keys.insert((&entry.destination, &entry.artifact))
        {
            return Err("initial cache identity or size invalid".into());
        }
    }
    Ok(())
}

/// Direct byte equality against the authored expected payload, not a digest or signature.
pub fn payload_matches(expected: &[u8], received: &[u8]) -> bool {
    expected == received
}

struct Active {
    index: usize,
    wire_payload: Vec<u8>,
    received: usize,
}
type Cache = BTreeMap<(String, ArtifactKey), Vec<u8>>;

fn start(
    index: usize,
    tick: u64,
    policy: Policy,
    artifacts: &BTreeMap<ArtifactKey, Vec<u8>>,
    cache: &mut Cache,
    rows: &mut [RequestResult],
) -> Option<Active> {
    let row = &mut rows[index];
    let expected = &artifacts[&row.request.artifact];
    row.started_tick = Some(tick);
    let key = (
        row.request.destination.clone(),
        row.request.artifact.clone(),
    );
    let local = row.request.source == row.request.destination;
    let mut cache_hit = false;
    if !local && policy == Policy::VerifiedCache && row.request.cache_allowed {
        if let Some(bytes) = cache.get(&key) {
            if payload_matches(expected, bytes) {
                cache_hit = true;
            } else {
                row.invalid_cache_entries += 1;
                cache.remove(&key);
            }
        }
    }
    if local || cache_hit {
        row.path = Some(if local { Path::Local } else { Path::Cache });
        row.status = Status::Validated;
        row.validated_bytes = expected.len();
        row.finished_tick = Some(tick);
        return None;
    }
    row.path = Some(Path::Link);
    row.status = Status::Running;
    let mut wire_payload = expected.clone();
    match row.request.fault {
        Fault::None => {}
        Fault::Corrupt => wire_payload[0] ^= 1,
        Fault::Truncate => {
            wire_payload.pop();
        }
        Fault::Interrupt { after_bytes } => wire_payload.truncate(after_bytes),
    }
    Some(Active {
        index,
        wire_payload,
        received: 0,
    })
}

fn aggregate(rows: &[RequestResult]) -> Totals {
    let mut totals = Totals::default();
    for row in rows {
        totals.planned += 1;
        totals.requested_bytes += row.requested_bytes;
        totals.link_bytes += row.link_bytes;
        totals.validated_bytes += row.validated_bytes;
        totals.invalid_cache_entries += row.invalid_cache_entries;
        match row.status {
            Status::Pending => totals.unfinished_pending += 1,
            Status::Queued => totals.unfinished_queued += 1,
            Status::Running => totals.unfinished_running += 1,
            Status::Validated => {
                totals.validated += 1;
                totals.latency_sum_ticks += row.finished_tick.unwrap() - row.request.arrival_tick;
            }
            _ => totals.failed += 1,
        }
        match row.path {
            Some(Path::Link) => {
                totals.remote_attempts += 1;
                totals.attempted_link_payload_bytes += row.requested_bytes;
            }
            Some(Path::Local) => totals.local_bytes += row.validated_bytes,
            Some(Path::Cache) => totals.cache_bytes += row.validated_bytes,
            None => {}
        }
    }
    totals
}

pub fn compare(scenario: &Scenario) -> Result<Vec<ArmResult>, String> {
    Policy::all()
        .into_iter()
        .map(|policy| simulate(scenario, policy))
        .collect()
}

/// Boundaries: advance the prior active transfer, then (except at the horizon)
/// dispatch FIFO queued work and admit ready requests into the bounded queue.
pub fn simulate(s: &Scenario, policy: Policy) -> Result<ArmResult, String> {
    validate(s)?;
    let artifacts: BTreeMap<_, _> = s
        .artifacts
        .iter()
        .map(|a| (a.key.clone(), a.payload.clone()))
        .collect();
    let mut cache: Cache = s
        .initial_cache
        .iter()
        .map(|c| {
            (
                (c.destination.clone(), c.artifact.clone()),
                c.payload.clone(),
            )
        })
        .collect();
    let mut rows: Vec<_> = s
        .requests
        .iter()
        .cloned()
        .map(|request| RequestResult {
            requested_bytes: artifacts[&request.artifact].len(),
            request,
            status: Status::Pending,
            path: None,
            admitted_tick: None,
            started_tick: None,
            finished_tick: None,
            link_bytes: 0,
            validated_bytes: 0,
            invalid_cache_entries: 0,
        })
        .collect();
    let mut queue = VecDeque::new();
    let mut active: Option<Active> = None;
    let (mut peak_queue, mut peak_active, mut peak_link) = (0, 0, 0);
    let mut end = s.horizon_ticks;
    for tick in 0..=s.horizon_ticks {
        if let Some(mut transfer) = active.take() {
            let sent = s
                .link_bytes_per_tick
                .min(transfer.wire_payload.len() - transfer.received);
            transfer.received += sent;
            peak_link = peak_link.max(sent);
            let row = &mut rows[transfer.index];
            row.link_bytes += sent;
            if transfer.received == transfer.wire_payload.len() {
                let expected = &artifacts[&row.request.artifact];
                row.finished_tick = Some(tick);
                row.status = if matches!(row.request.fault, Fault::Interrupt { .. }) {
                    Status::Interrupted
                } else if transfer.wire_payload.len() != expected.len() {
                    Status::Truncated
                } else if !payload_matches(expected, &transfer.wire_payload) {
                    Status::Corrupt
                } else {
                    Status::Validated
                };
                if row.status == Status::Validated {
                    row.validated_bytes = expected.len();
                    if policy == Policy::VerifiedCache && row.request.cache_allowed {
                        cache.insert(
                            (
                                row.request.destination.clone(),
                                row.request.artifact.clone(),
                            ),
                            transfer.wire_payload,
                        );
                    }
                }
            } else {
                active = Some(transfer);
            }
        }
        if rows.iter().all(|r| r.status.terminal()) {
            end = tick;
            break;
        }
        if tick == s.horizon_ticks {
            break;
        }
        while active.is_none() {
            let Some(index) = queue.pop_front() else {
                break;
            };
            active = start(index, tick, policy, &artifacts, &mut cache, &mut rows);
        }
        loop {
            if active.is_some() && queue.len() >= s.queue_capacity {
                break;
            }
            let next = (0..rows.len())
                .filter(|&i| {
                    rows[i].status == Status::Pending && rows[i].request.arrival_tick <= tick
                })
                .min_by_key(|&i| (rows[i].request.arrival_tick, i));
            let Some(index) = next else {
                break;
            };
            rows[index].admitted_tick = Some(tick);
            if active.is_none() {
                active = start(index, tick, policy, &artifacts, &mut cache, &mut rows);
            } else {
                rows[index].status = Status::Queued;
                queue.push_back(index);
            }
            peak_queue = peak_queue.max(queue.len());
            peak_active = peak_active.max(usize::from(active.is_some()));
        }
        peak_active = peak_active.max(usize::from(active.is_some()));
        if rows.iter().all(|r| r.status.terminal()) {
            end = tick;
            break;
        }
    }
    let totals = aggregate(&rows);
    let all_validated_makespan_ticks = (totals.validated == totals.planned).then_some(end);
    Ok(ArmResult {
        policy,
        observation_end_tick: end,
        all_validated_makespan_ticks,
        peak_queue,
        peak_active,
        peak_link_bytes_per_tick: peak_link,
        totals,
        requests: rows,
    })
}
