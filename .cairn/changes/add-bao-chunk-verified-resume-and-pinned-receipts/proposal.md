# Why

Two of the 4 active `proposed_only` no-go blockers in `/home/brittonr/git/onix-labs-mneme` come directly from `fabric-lab/shared-link-v1`:

- Both `arm:direct` and `arm:verified-cache` fail **`3/9` requests** (`corrupt`, `truncate`, `interrupt` after 2 bytes) because the transfer model performs whole-payload byte checks with zero chunk-level verification or resumable retry.
- Emitted `shared-link-v1` runs are currently `@unpinned` (`targetRepo: null`), preventing `onix-labs-mneme` from tracking revision staleness or clearing `retested_blocker`.

**Vault Sources:** `onix-labs-mneme` (`fabric-lab/shared-link-v1` blockers), `onix-insights-mneme/13-mneme-post-merge-audit-invariants.adoc` (`bao-tree` / FastCDC verified spans), `17-cross-vault-reconciliation-bridges-2026-11-26.adoc`.

# What Changes

- Add a third `chunk-verified-resume` policy arm to `shared-link-v1` modeling BLAKE3/`bao-tree` incremental chunk verification + resumable retry after `corrupt`/`truncate`/`interrupt_after_bytes` faults.
- Pin `source_repo` and exact git `source_revision` on emitted `mneme.lab-run.v1` receipts (`inputs.json`, `results.json`, `COMPLETE`) so re-running `shared-link-v1` cleanly resolves the `onix-labs-mneme` blockers.
