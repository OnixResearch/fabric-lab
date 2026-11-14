# Fabric Lab synthetic shared-link report

All durations are logical ticks and bytes are tiny authored payloads.

| Policy | Validated/planned | Failed | Unfinished | Remote attempts | Link bytes | Validated bytes | Observation end (ticks) | All-validated makespan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| direct | 6/9 | 3 | 0 | 8 | 40 | 36 | 20 | null |
| verified-cache | 6/9 | 3 | 0 | 6 | 28 | 36 | 14 | null |

The full input and every request remain in inputs.json/results.json, including failed and unfinished requests. Observation end is the all-terminal boundary or horizon; it does not imply all requests validated. All-validated makespan is absent if any request failed or remains unfinished.

Link bytes include corrupt, truncated and interrupted traffic; validated bytes count only exact matches. Requested bytes cover all planned requests. Attempted link payload bytes count the full expected size of every started remote request, even if only a prefix moves. Local/cache bytes are validated logical reuse and consume zero modeled link time. End-to-end latency sums include validated requests only and must be read with their count/planned count.

Both policies share the same FIFO dispatcher, local availability, request-bound faults and limits. The cache arm rechecks exact name/generation/destination and payload equality. Fault-bearing requests are explicitly non-cacheable and remote in both arms, so cache hits cannot hide fault exposure. Cache entries have no eviction or expiration in this bounded seed; old generations are separate identities.

No real node, NIC, GPU, network stack, transfer owner, cryptographic hash, storage durability or zero-copy mechanism was executed. This simulation does not establish physical throughput, heterogeneous hardware capability, production security or replay. No retries/resumption are modeled. Source revision is explicitly unrecorded; suite/package labels are not content hashes. Presence of the empty COMPLETE marker means artifact publication finished, not all requests succeeded.
