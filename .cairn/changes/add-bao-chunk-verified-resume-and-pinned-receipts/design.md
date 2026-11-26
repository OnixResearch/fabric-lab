# Design: `bao-tree` Chunk-Verified Resume Arm & Pinned `mneme.lab-run.v1` Receipts

## 1. `chunk-verified-resume` Policy Arm
- Partition transferred artifacts into verified chunks with incremental digest checks so mid-stream corruption, truncation, or interruption retries only unverified chunks, driving `failed_requests: 3 -> 0` while keeping invalid/corrupt chunks strictly out of cache.
- Report comparative `failed_requests`, `link_bytes`, and `retry_chunks` across `direct`, `verified-cache`, and `chunk-verified-resume`.

## 2. Pinned Lab Receipts
- Include `source_repo = "OnixResearch/fabric-lab"` and exact git commit SHA in `inputs.json`/`results.json` so `mneme lab ingest` pins the verdict and clears stale blockers.

## Verification Plan
- `cargo test` confirming `chunk-verified-resume` achieves `0/9` failed requests across `corrupt`/`truncate`/`interrupt` scenarios with zero cache poisoning and emits valid pinned `mneme.lab-run.v1` receipts.
