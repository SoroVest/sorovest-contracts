# Architecture

## Contracts and how they relate

```
            create_schedule / claim / revoke
  grantor ───────────────┐
                          ▼
             ┌─────────────────────┐
             │     vesting-core    │◄──── beneficiary (claim)
             │  (schedule storage, │
             │   escrow, math)     │
             └──────────▲──────────┘
                         │ cross-contract call,
                         │ per grant in a batch
             ┌───────────┴───────────┐
   grantor ─►│        factory        │
             │ (batch_create_schedules)│
             └────────────────────────┘

             ┌────────────────────────┐
   recorder ►│        registry        │◄─── frontend reads
             │ (by-grantor /          │      (schedules_by_*)
             │  by-beneficiary index) │
             └────────────────────────┘
```

`vesting-core` is the only contract that holds funds. `factory` never escrows
anything itself — it's a thin fan-out that calls `vesting-core::create_schedule`
once per grant in a batch, so one grantor signature can onboard many
beneficiaries. `registry` is purely an index for frontend discovery; nothing
about correctness of fund movement depends on it, which is why it's an
independent contract rather than logic inside `vesting-core`.

## Why a separate registry instead of events-only discovery

Soroban contract events are not queryable by arbitrary filters without running
an off-chain indexer against RPC history. For a project at this stage (no
indexing infrastructure yet), an on-chain registry contract gives "schedules
I created" / "schedules vesting to me" lookups directly from any RPC node, at
the cost of an extra transaction per schedule to call `record_schedule`. This
is a deliberate scope tradeoff for the genesis version — a future version
could move to events + an off-chain indexer once that infrastructure exists,
without changing `vesting-core`'s interface.

## Storage tiers

- **Instance storage**: `vesting-core`'s schedule-id counter, `registry`'s
  admin address. Small, read on nearly every call.
- **Persistent storage**: individual `VestingSchedule` records (keyed by
  schedule id, TTL-bumped on write), `registry`'s recorder allowlist and
  per-address schedule-id lists.

## Error handling

Every public entry point returns `Result<_, ContractError>` (or the
contract's own error enum) rather than panicking on invalid input — the only
panics are genuine Soroban-SDK-level failures (e.g. a failed cross-contract
call), not conditions the contract itself can anticipate and reject cleanly.
