# Working in Fabric Lab

Build bounded comparative experiments about artifact and state exchange. Read the architecture, protocol and pinned source review before adding an adapter or changing semantics.

## Core and effects

Keep policy, validation, simulation and aggregation in a pure deterministic Rust core. Keep filesystem publication, process/network I/O, credentials, clocks and physical measurements in explicit shells. Reuse owner transfer and content contracts; do not create a production transport, registry, storage engine, admission authority or cluster controller here.

Every experiment needs finite workload, payload, queue, time, attempt and evidence bounds. Fix identities before an effect. An observation or cache listing cannot grant resources, admission, cleanup or release. Cancellation requested, cancellation observed, transport completion, content verification and downstream admission remain distinct.

## Evidence

- Retain every planned request, including failed, incomplete and unresolved outcomes. Use explicit populations and denominators.
- Distinguish requested payload, attempted payload, link traffic, verified content, local reuse and cache reuse. Retries/failure traffic remain in total cost.
- Label authored bytes/ticks and physical measurements separately. Missing instruments are unknown, never zero.
- Preserve source, workload, artifact, generation, attempt/fence, destination and observation provenance. Do not use a mutable name or weak checksum as a content-integrity authority.
- Exact toy byte comparison is not a cryptographic protocol. Synthetic node labels are not qualified machines. Repeated simulation is not external replay evidence.
- Do not infer physical throughput, zero-copy, residency, durability or admission from a successful transfer alone.
- Keep raw credentials, private handles and unbounded logs out of artifacts. Use only explicitly selected experiment-owned resources.

## Changes and checks

Update OpenSpec proposal/design/tasks/requirements before experiment semantic changes. State the hypothesis, baseline, held-constant factors, changed factor, bounds, metric populations and limitations. Update task checkboxes from observed evidence.

Use `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, and the bounded benchmark. Run `nix flake check --no-update-lock-file` where Nix is available. Report configured versus executed platform scope. Test meaningful invariants and failures rather than mirroring implementation.

Publish into a new output directory with an existing parent and create empty `COMPLETE` last. Preserve incomplete output without falsely marking it complete. Keep ordinary generated runs under ignored `runs/`; commit only compact reviewed evidence with provenance.
