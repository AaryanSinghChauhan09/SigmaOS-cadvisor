# SigmaOS-cadvisor

Runbook/plan executor CLI for SigmaOS — executes validated step plans fail-fast for ops/maintenance tasks.

- **Category:** System
- **Engine:** ops
- **Language:** Rust

## Usage

```sh
sigmaos-cadvisor <command>
```

Cadvisor-style container/system metrics is planned scope; current implementation is the runbook executor core.

## Build & Test

```sh
cargo build
cargo test
```

Tests follow AAA pattern (`tests/integration_test.rs`).

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
