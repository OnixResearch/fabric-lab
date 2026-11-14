# Transfer comparison requirements

## Requirement: matched bounded inputs

The runner SHALL compare named policies over the same request population, local availability, artifact bytes, fault assignments, rate, queue and horizon. Input identity ambiguity and unbounded sizes SHALL fail validation.

### Scenario: cache as the changed factor

Given identical remote demands, when `verified-cache` runs, reuse is allowed only for matching destination/name/generation and exact bytes. The direct policy still uses the common local-availability rule.

## Requirement: verified delivery and complete costs

The runner SHALL preserve every planned request, its phase, logical link traffic and outcome. Corrupt, truncated, interrupted and unfinished transfers SHALL NOT count as validated. Link costs SHALL include unsuccessful work.

### Scenario: poisoned cache

Given a matching cache key containing wrong bytes, when the request reaches the dispatcher, discard that entry and attempt a transfer; the poisoned entry is not a successful cache hit.

### Scenario: equal fault exposure

Given a fault-bearing request, input validation requires it to be remote and non-cacheable. Both policies exercise that request's modeled link fault.

### Scenario: horizon

Given unfinished work, at the horizon count transfers completing at that boundary, retain pending/queued/running rows and do not start another request. All-validated makespan remains absent unless every planned request validated.

## Requirement: truthful repeatable publication

The CLI SHALL emit inputs, results, summary and empty completion marker in order into a new directory with an existing parent. Existing output SHALL NOT be overwritten. Logical timing/content results SHALL NOT be labeled physical measurements or owner qualification.

### Scenario: deterministic run

Given the same build and authored fixture, two successful fresh runs produce identical artifacts. This is local repeatability, not external replay.

### Scenario: incomplete output

Given a publication failure before the content files complete, the empty `COMPLETE` marker is absent. Marker presence establishes artifact publication, not universal request success.
