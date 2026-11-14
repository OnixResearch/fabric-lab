# Seed shared-link comparison

## Why

Artifact reuse can change link work and queue waiting, while corrupt or partial transfers can falsely inflate completion measurements. A bounded model makes these factors and their accounting explicit before physical adapter work.

## Change

Add a pure Rust simulation of matched direct and verified-cache policies, exact authored payload checking, one finite shared link/queue, request-bound faults, complete request and byte accounting, deterministic fresh-directory reports and Rust/Nix/CI scaffolding.

## Scope

This seed uses logical ticks and authored bytes only. Real transports, cryptographic/content authority, resumable protocols, hardware performance, heterogeneous capabilities, zero-copy and replay qualification remain future work with existing owners.
