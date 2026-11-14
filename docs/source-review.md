# Pinned source review

Reviewed 2026-11-14 for repository boundaries. This is inspection of selected current source files, not an executed integration, exhaustive audit or hardware qualification.

| Owner and observed revision | Inspected source | Observed boundary |
| --- | --- | --- |
| Mantle `8fa84260ddc5ccfd01f12d09908038cf03cf472f` | [distributed/remote_transfer.rs](https://github.com/OnixResearch/mantle/blob/8fa84260ddc5ccfd01f12d09908038cf03cf472f/crates/crunch-build/src/distributed/remote_transfer.rs) | Defines bounded remote transfer identities, artifacts, chunk/byte/control limits and delegates policy to `crunch_remote_core::transfer`. Its declared pure boundary excludes transport and admission. |
| Mantle, same revision | [src/remote_transfer.rs](https://github.com/OnixResearch/mantle/blob/8fa84260ddc5ccfd01f12d09908038cf03cf472f/src/remote_transfer.rs) | Shell owns file/spool/checkpoint effects. Inspected `write_remote_transfer_data_chunk_request` validates prepared content and receiver credit, reserves a chunk before reading it, bounds the encoded control header and writes through an explicit writer. Completion/admission facts are separate types. The receiver's full implementation was not audited for this seed. |
| Aspen/Molten `7c854d24d143ce788458e73e38500cfd31153896` | [content_replication/mod.rs](https://github.com/brittonr/aspen/blob/7c854d24d143ce788458e73e38500cfd31153896/crates/molten-core/src/content_replication/mod.rs), [ports.rs](https://github.com/brittonr/aspen/blob/7c854d24d143ce788458e73e38500cfd31153896/src/content_replication/ports.rs) | Separates deterministic replication policy from authority, membership, placement, resource, transport, content verification, durability, retention and receipt ports. |
| Aspen/Molten, same revision | [service/execution.rs](https://github.com/brittonr/aspen/blob/7c854d24d143ce788458e73e38500cfd31153896/src/content_replication/service/execution.rs) | Transfer execution acquires/validates a pin, fetches, validates an envelope and independently verifies content before a verified operation. Cancelled, uncertain, unavailable and timeout results remain distinct. Cleanup passes through explicit retention authorization. |

These observations justify consuming owner contracts and preserving their boundaries. They do not establish every adapter is ready, every transport is supported, recovery is qualified, or real cluster resources are available. Fabric Lab's seed implements none of those owner protocols and copies no production implementation.

The Rust/Nix/CI scaffold follows the already verified Systems Lab pattern with Fabric Lab names and the same pinned Rust 1.85.1 toolchain. Configured platforms require their own observed validation; source review does not supply that evidence.
