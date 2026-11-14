# Architecture

## Seed boundary

The pure library accepts an explicit scenario and policy and produces bounded request rows and aggregates. Artifact payloads are authored tiny byte arrays. The shell selects the fixture, serializes it and the results, and publishes files. No source content is imported from an owner repository.

Both arms have common local availability, request order, service rate, queue capacity, horizon and fault assignments. The changed factor is remote cache reuse. A local read returns the authored expected payload. A cache hit must match destination, artifact name, generation and exact expected bytes. Corrupt matching entries are removed before the same request goes to the link. Old generations remain different keys; there is no eviction/expiration model.

One FIFO dispatcher starts requests only when the previous active transfer has ended. Local/cache hits at its head finish immediately and use no link bytes. They do not bypass a queued earlier request. Pending requests wait for admission when the two-slot queue is full. Queue capacity is separate from the single active slot.

The expected payload is trusted input to this authored simulation. Exact equality is sufficient to establish its modeled delivery invariant, but supplies no authenticity or hostile-party security. A physical adapter must use the selected owner's qualified cryptographic/content identity and integrity receipt.

## Future owner adapters

Mantle already separates bounded pure transfer decisions from a receiver/spool/checkpoint shell. Molten already separates transport receipt from content verification and durable operation recording. Consume their scoped contracts and observations, including unsuccessful/uncertain results. Do not replace their attempt/fence, admission, reservation, retention or cleanup semantics.

A future adapter should bind exact owner/source revisions, selected transport, artifact identity, attempt/fence, source/destination incarnation, effective limits, preparation and instrument/clock identities. It should preserve verification and downstream admission separately. The seed does not yet expose or execute such an adapter.

Fabric Lab measures transfer behavior; Systems Lab can consume its bounded results when evaluating whole-task consequences. A transfer result does not by itself establish accepted useful work, a deployment default, physical release or a reusable component extraction decision.
