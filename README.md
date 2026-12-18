# Fabric Lab

Comparative experiments in artifact and state exchange across heterogeneous systems: locality, verified reuse, shared-link contention, interruption, and recovery.

The first executable is a dependency-free Rust simulation of nine tiny authored artifact requests sharing one bounded link. It compares direct transfer with verified destination-cache reuse. Exact payload checking keeps corrupted, truncated and interrupted traffic distinct from completed artifact delivery. It executes no real transport or hardware measurement.

## Run the seed

```sh
nix develop
cargo test --locked
mkdir -p runs
cargo run --locked -- benchmark --out runs/first-baseline
```

Rust is pinned to 1.85.1. The Cargo commands also work with that toolchain outside Nix. The output directory must be new and its parent must exist. The runner writes `inputs.json`, `results.json`, `summary.md`, and an empty `COMPLETE` marker last. Presence of the marker means publication completed; it does not mean all requests succeeded.

## Implemented experiment

| Area | Seed scope |
| --- | --- |
| Workload | Nine requests, five artifact identities, tiny expected byte payloads |
| Policies | `direct` and `verified-cache`, with common local availability and FIFO dispatch |
| Capacity | One active transfer, two waiting slots, two logical bytes per tick |
| Bounds | Horizon 64 ticks, one attempt per request, no automatic retries |
| Identity | Exact artifact name, generation and destination; every cache hit checks payload equality |
| Failure exposure | Corrupt, truncated and interrupted requests are bound to their IDs and explicitly non-cacheable in both arms |
| Results | Every request, phase/timestamps, complete outcomes, link/attempted/requested/validated/local/cache bytes |

The node names describe fixture roles only. The seed does not establish CPU/accelerator topology, cryptographic identity, physical bandwidth, storage durability, zero-copy behavior or actual owner integration. Cache lookup/validation and local access take zero modeled time; real costs need separate instruments.

## Ownership

| Owner | Responsibility retained there |
| --- | --- |
| [Mantle](https://github.com/OnixResearch/mantle) | Build/artifact transfers, owned content identities, bounded receiver-driven sessions and admission |
| [Aspen / Molten](https://github.com/brittonr/aspen/tree/molten) | Replication, placement, resource/retention authority, transfer execution and durable receipts |
| Existing transports | Actual I/O, authentication, framing, congestion and platform support |
| [Systems Lab](https://github.com/OnixResearch/systems-lab) | Whole-system composition and end-to-end work outcomes |
| [ChaosControl](https://github.com/brittonr/chaoscontrol) | Supported fault execution and replay qualification |
| Fabric Lab | Matched transfer experiments, workload/cohort definitions, measurement joins and scoped comparisons |

The user chose a standalone fabric lab from the previously proposed Systems Lab track. This repository starts with experiment mechanics and bounded integration work. It grants no production dispatch, allocation, cleanup or release authority.

## Read next

- [Architecture](docs/architecture.md)
- [Experiment protocol](docs/experiment-protocol.md)
- [Pinned source review](docs/source-review.md)
- [Research roadmap](docs/roadmap.md)
- [Contribution instructions](AGENTS.md)
- [Seed OpenSpec change](openspec/changes/seed-shared-link-comparison/proposal.md)
- [Executed bootstrap evidence](evidence/bootstrap/README.md)
- [How the labs fit together](docs/lab-map.md)

## Validation

The seed passed 11 tests, formatting and Clippy with warnings denied. Two local runs produced byte-identical artifacts. [GitHub CI](https://github.com/OnixResearch/fabric-lab/actions/runs/43618043314) passed the pinned Nix checks, build and seed experiment on its Linux runner. [Retained evidence](evidence/bootstrap/README.md) records the exact scope, source hashes and results.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
