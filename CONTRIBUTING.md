# Contributing to sorovest-contracts

## Setup

```bash
git clone git@github.com:SoroVest/sorovest-contracts.git
cd sorovest-contracts
rustup target add wasm32v1-none
cargo test --workspace
```

## Workflow

1. Open an issue describing the change before starting significant work.
2. Branch off `main`.
3. Add tests for any behavioral change — vesting-math changes in particular need
   boundary-case coverage (before start, before cliff, exactly at cliff, exactly at
   end, past end, revoked) in `contracts/vesting-core/src/math.rs`.
4. `cargo test --workspace` must pass locally before opening a PR.
5. `stellar contract build` must succeed for every contract whose code you touched.
6. Open a PR against `main`. CI runs the same checks.

## Code style

- No `unsafe`. No `std` in contract crates (`#![no_std]`).
- Validate inputs at the entry point (`create_schedule`, `batch_create_schedules`,
  `record_schedule`) before any storage write or token transfer.
- Prefer returning a `contracterror` enum variant over `panic!`/`assert!` for any
  condition a caller can trigger with bad input.
- Keep pure computation (see `math.rs`) separate from storage/auth so it stays cheap
  to unit-test and fuzz in isolation.
