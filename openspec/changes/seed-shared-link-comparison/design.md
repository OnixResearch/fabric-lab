# Design

Separate pure validation, simulation and aggregation from CLI parsing, serialization and filesystem publication. Use explicit bounded inputs without clocks, random generators or network calls in the core.

One FIFO dispatcher and active link are common across both arms; remote cache reuse is the changed factor. Both policies have the same local availability. Match cached content by destination/name/generation and exact payload bytes, discard poisoned entries and never cache a failed transfer. Fault-bearing requests are forced through the link in both arms by their validated non-cacheable request contract.

Advance prior active traffic first at each boundary. Count an exact horizon completion and stop before new dispatch. Keep pending, queued and running work distinct. Preserve corrupt, truncated and interrupted traffic in link costs; never equate observation end with all requests validated.

See the [protocol](../../../docs/experiment-protocol.md) for exact fields, bounds, publication and limitations, and [architecture](../../../docs/architecture.md) for existing-owner responsibilities.
