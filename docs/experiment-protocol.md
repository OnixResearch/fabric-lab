# Experiment protocol

## Authored fixture: `shared-link-v1`

Nine requests arrive at tick zero. Artifact identities include `weights` generations 1 and 2 plus three independent fault cases. Expected payload sizes are four, five or six bytes. The link moves at most two bytes per tick, admits one active transfer and two queued requests, and stops at horizon 64. Each request makes at most one remote attempt; no retry or resumable checkpoint is modeled.

Requests include a local read, first fetch, repeated fetch, another destination, a new generation, three fault cases, and a late-in-order repeat. The fixture's `cpu-a` and `accelerator-b` strings are labels; they do not imply observed heterogeneity or performance.

| Policy | Behavior |
| --- | --- |
| `direct` | Use common local availability; every remote request traverses the link |
| `verified-cache` | Use the same local rule; reuse a remote cached payload only after exact destination/name/generation lookup and byte validation |

The common input carries the complete initial cache; the seed starts it empty. Only the cache arm consults/populates it. Successful cacheable remote deliveries may populate it; failures cannot. Fault-bearing requests must be remote and `cache_allowed=false`, enforced by validation. Fault outcomes therefore remain exposed in both arms even if content could otherwise be reused.

## Boundary ordering

At tick `t`, advance the active transfer started before `t` by at most the link rate. When its supplied payload ends, verify it against the expected bytes or record the explicit interruption. Completion at the horizon counts. After that boundary no new work starts at the horizon.

Before the horizon, dispatch queued work in FIFO order when the link is idle. A local/cache completion may allow another head request to start at the same boundary. Admit eligible pending requests in `(arrival_tick, input_order)` order until the active slot and waiting queue are full. At each boundary, stop early if all requests are terminal.

Corruption flips one byte while retaining size. Truncation removes the final byte. Interruption supplies only the configured strict prefix and fails explicitly even when that prefix matches. A remote attempt with a zero-length supplied payload occupies one logical tick before reporting failure. These are authored outcomes, not injected faults in a real transport.

Pending, queued and running requests retain separate unfinished outcomes at the horizon. A queued request has an admission time but no start time. An unfinished active request retains bytes moved so far, without claiming a validated payload.

## Metrics and populations

| Quantity | Definition |
| --- | --- |
| Planned/validated/failed/unfinished | Mutually exclusive outcomes cover all planned requests; unfinished has pending/queued/running subcounts |
| Requested bytes | Sum of full expected payload size for every planned request |
| Remote attempts | Number of requests that started the link path, including failures/unfinished requests |
| Attempted link payload bytes | Full expected size of every started link request, even if only a prefix moves |
| Link bytes | Actual authored bytes progressed on the shared link, including bad/partial traffic |
| Validated bytes | Full expected size for exact validated deliveries only |
| Local/cache bytes | Validated logical reuse by path; no modeled link traffic or physical memory saving claim |
| Latency sum | Finish minus arrival for validated requests only; denominator is validated count, with planned count beside it |
| Queue wait | Per-row start minus admission where both exist; pending admission delay is separately recoverable |
| Observation end | First all-terminal boundary, otherwise horizon; failed terminals count toward ending observation |
| All-validated makespan | End time only when every planned request validated; absent for failed or unfinished work |

Do not call the shorter observation interval a complete-work speedup when faulted requests remain. The same failure population is retained. Logical bytes per tick are not network bandwidth or tasks per second.

## Publication and provenance

`inputs.json` retains the entire scenario, including configured bounds, expected bytes and faults. `results.json` retains every request/arm, phase and counts. `summary.md` is a human projection. Empty `COMPLETE` is created only after the three content files have been written. The parent must exist and the output directory must be new. Publication failure can leave an incomplete directory without a marker.

Raw reports explicitly leave source revision unrecorded. Scenario/package labels are not content hashes. Retained bootstrap evidence binds exact source hashes separately. Byte-identical repeated reports establish local determinism, not distributed replay, statistical replication or external integrity verification.

## Physical qualification

Future measured runs must pin machines, topology, negotiated transport, artifact/content identities, source/receiver limits, cache preparation, queue policy, encryption/compression state, versions and instruments. Include protocol overhead, failed/retried work, CPU/memory/validation costs and cleanup. Distinguish application payload, encoded bytes, transport counters and hardware-link counters, including their overlap.

Use matched workloads and repeated paired/counterbalanced cohorts for local, remote, cached, competing and interrupted transfers. Bound clock uncertainty and instrument resolution. Retain unavailable/missing measurements as unknown. No transport, driver, NIC, GPU or zero-copy capability is qualified by the seed or by source review alone.
