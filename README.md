# sorovest-contracts

![Rust](https://img.shields.io/badge/Rust-1.84+-orange?logo=rust)
![Soroban SDK](https://img.shields.io/badge/soroban--sdk-28.0.0-blueviolet)
![License](https://img.shields.io/badge/license-MIT-green)
![CI](https://github.com/SoroVest/sorovest-contracts/actions/workflows/test.yml/badge.svg)

Soroban smart contracts powering **SoroVest** — token vesting & grants for Stellar.

## What It Does

SoroVest lets a grantor lock a token amount for a beneficiary and release it on a linear
schedule, with an optional cliff before anything unlocks. It covers the gap between
"hand someone tokens all at once" and "build a custom vesting contract per project" —
the kind of table-stakes tooling other ecosystems already have (Sablier, Hedgey) that
Soroban doesn't yet.

**Use cases:** contributor/employee token grants with a cliff and revocability,
investor allocations that vest over time, community grants distributed to many
addresses in one transaction.

## Contracts

| Contract | Purpose |
|---|---|
| [`vesting-core`](contracts/vesting-core) | Core schedule lifecycle: `create_schedule`, `vested_amount`, `claim`, `revoke`. |
| [`factory`](contracts/factory) | `batch_create_schedules` — create many schedules (e.g. a whole team or grant round) in one call. |
| [`registry`](contracts/registry) | On-chain index of schedules by grantor and by beneficiary, for frontend discovery. |

### Vesting model

- **Cliff**: nothing is claimable before `start_time + cliff_duration`. At the cliff
  instant, the amount accrued since `start_time` unlocks at once — the cliff does not
  reset the clock.
- **Linear release**: between the cliff and `start_time + vesting_duration`, the vested
  amount is `total_amount * elapsed / vesting_duration`, truncated down.
- **Claim**: the beneficiary can claim the vested-but-unclaimed balance at any time,
  not just at the end.
- **Revoke**: if a schedule was created `revocable = true`, the grantor can revoke it
  before it finishes. The amount vested up to that instant is frozen and remains
  claimable by the beneficiary; the unvested remainder returns to the grantor
  immediately.

### Batch creation and cross-contract auth

`factory::batch_create_schedules` fans out to `vesting-core::create_schedule` once per
grant via a cross-contract call. The grantor's authorization for each `create_schedule`
call happens **two levels deep** in the call tree (caller → factory → vesting-core),
not at the root. A client building this transaction needs to include an explicit auth
entry scoped to each nested `create_schedule` invocation — a plain root-level signature
is not enough. The test suite exercises this with
`env.mock_all_auths_allowing_non_root_auth()`; the SDK package should build the
equivalent real auth entries when assembling the transaction.

## Local Setup

### Prerequisites

- Rust 1.84+ with the `wasm32v1-none` target
- [stellar-cli](https://developers.stellar.org/docs/tools/cli/install-cli) v25.2.0+

```bash
rustup target add wasm32v1-none
```

### Build

```bash
cd contracts/<name> && stellar contract build
```

### Test

```bash
cargo test --workspace
```

## Deployed Contracts (Testnet)

| Contract | Contract ID |
|---|---|
| `vesting-core` | `CCI3XINKRG6HHKZJIWIAHYDJ4DQTTTKYHUK2NCMENK74ALWBFFGVZZ4S` |
| `factory` | `CB6ETKZACFK43LOP2L2P6J5MCC3RZX3XVI6EYHGG4RF2GMHE3C4X32HB` |
| `registry` | `CB4UJSFBEEQ6PPLK7S2Q523XP6L7E3ZT6SGDBDAABFL4CSSGZN7DWAPF` |

Network: Soroban Testnet (`Test SDF Network ; September 2015`). Deployed 2026-12-08. Wasm hashes and the registry's admin/trusted-recorder config are recorded in [`docs/deployments/testnet.json`](docs/deployments/testnet.json).

**Known gap:** the registry is initialized with `vesting-core` and `factory` as trusted recorders, but neither contract (nor the SDK) currently calls `record_schedule` anywhere — the registry is administratively ready but not yet wired into the create-schedule flow, so `schedules_by_grantor`/`schedules_by_beneficiary` will return empty until that integration is added.

## License

MIT — see [LICENSE](LICENSE).
