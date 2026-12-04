# Security Policy

## Scope

This repository contains the on-chain Soroban contracts for SoroVest
(`vesting-core`, `factory`, `registry`). These contracts hold escrowed tokens on
behalf of grantors and beneficiaries, so correctness of the vesting math and
authorization checks directly protects user funds.

## Known risk areas

- **Vesting math** (`contracts/vesting-core/src/math.rs`): integer truncation,
  overflow on very large `total_amount` × `vesting_duration` products, and
  off-by-one behavior at the cliff/end boundaries. Covered by unit tests in the
  same file; any change here should add boundary-case tests before merging.
- **Revocation accounting** (`VestingCore::revoke`): must freeze the vested
  amount at the instant of revocation and never allow a beneficiary to later
  claim more than that frozen amount, even though `vested_amount` would
  otherwise keep increasing with time.
- **Cross-contract auth** (`factory::batch_create_schedules` → `vesting-core`):
  the grantor's authorization is required two calls deep, not at the root. A
  misconfigured client-side auth entry could either fail safely (the call
  reverts) or, if a client authorizes a *different* schedule's parameters than
  what's actually submitted, could coincidentally entitle the wrong parameters
  — contracts validate inputs defensively, but SDK implementers must build the
  real auth tree correctly rather than relying on a loose root signature.
- **Registry recorder trust** (`registry::record_schedule`): the registry has no
  way to verify a recorded schedule actually exists on `vesting-core` — it
  trusts whichever addresses the admin has added via `add_recorder`. Compromise
  of the admin key, or adding an untrusted recorder, lets an attacker insert
  false entries into the discovery index (this does not move funds; it only
  pollutes `schedules_by_grantor`/`schedules_by_beneficiary` lookups).

## Reporting a vulnerability

Do not open a public GitHub issue for a suspected vulnerability that could put
escrowed funds at risk. Open a private security advisory on this repository
(GitHub → Security → Report a vulnerability) instead, with reproduction steps
and, if possible, a failing test case.

## Audit status

These contracts have not yet undergone an external security audit. Treat them
as pre-audit / testnet-stage until noted otherwise in this file.
