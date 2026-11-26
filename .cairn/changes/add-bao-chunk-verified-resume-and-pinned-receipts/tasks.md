# Tasks

## Phase 1 — `chunk-verified-resume` Policy Arm
- [ ] Add `chunk-verified-resume` arm to `shared-link-v1` with incremental chunk verification and resumable retry across `corrupt`/`truncate`/`interrupt` faults.
- [ ] Assert zero cache poisoning and measure comparative link bytes against `direct` and `verified-cache`.

## Phase 2 — Pinned Receipts & Verification
- [ ] Emit pinned `source_repo` + `source_revision` metadata for `mneme lab ingest`.
- [ ] Add regression tests and pass `cargo test` and `cargo clippy --all-targets -- -D warnings`.
