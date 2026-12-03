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

## Cross-Repo Rising-Tide Mandate

- **Never work around upstream bugs locally — fix them upstream:** Whenever an experiment, workflow, or integration uncovers a bug, missing primitive, performance bottleneck, or ergonomic gap in any of our repositories (`OnixResearch/*`, `onixcomputer/*`, `brittonr/*` — including `lattice`, `kiln`, `mneme`, `cairn`, `vein`, `octet`, `noble-lang`, `onix-core`, `OnixOS`, `rsi-lab`, and all `*-lab` repos), spawn a dedicated swarm worker (with a narrow Kiln claim) to fix it upstream in that repository with regression tests and merge to `main`, then immediately update the consuming repository and verify end-to-end.
- **No silent local workarounds:** Do not leave permanent monkey-patches or copy-pasted fallbacks in one repo for defects that belong in another owned repo; every improvement compounds across the entire ecosystem (*rising tides raise all ships*).

## Lattice-First Orchestration Mandate

- **Orchestrate multi-step & multi-lab workflows in Lattice (`*.ncl`), not Python or Bash glue:** Whenever a workflow chains two or more stages, invokes multiple `OnixResearch/*-lab` or fleet binaries, fans out parallel checks/arms, or branches on pass/fail/promotion gates, author and run it as a typed **Lattice Nickel DAG (`*.ncl`)** via `lattice` (calling compiled Rust CLIs directly from Lattice nodes, using native `Condition`, `Merge(All)`, and `Merge(First)` edges) rather than writing sequential Python or Bash orchestrator scripts.
- **Keep leaf helpers thin and atomic:** Python or shell scripts are strictly for single-node atomic compute/adapters (e.g., thin JSON formatting, GPU worker kernels, or single-stage unit logic), never for multi-stage pipeline orchestration, ad-hoc retry loops, or stringing together multiple lab tools.
- **Fix Lattice upstream when orchestration hits a gap:** If a workflow cannot be expressed cleanly in Lattice (e.g., missing node policy, timeout/resume behavior, or conditional merge edge case), apply the **Cross-Repo Rising-Tide Mandate** — fix it upstream in `OnixResearch/lattice` with regression tests and merge to `main` instead of falling back to Python/Bash orchestration.
