# pass-scope

`pass-scope` refuses a pass record that names no limit. A pass that names `shared-gpu-not-a-rate` may be recorded only as that named pass. The record has no rate field.

Sitting notes already say a shared GPU pass is not a rate, a layout name is not a drift figure, and a matching tip is not a safety certificate.

This is an independent crate. The library has no dependencies.

## Install

The library name is `pass_scope`.

```rust
use pass_scope::{record_pass, SHARED_GPU_NOT_A_RATE};

let pass = record_pass("shared-gpu-observe", SHARED_GPU_NOT_A_RATE).unwrap();
assert_eq!(pass.limit, SHARED_GPU_NOT_A_RATE);
assert!(record_pass("shared-gpu-observe", "").is_err());
```

## Level 1 — a limit is required

An empty limit refuses. The pass is not recorded.

## Level 2 — shared GPU is a named pass

`shared-gpu-not-a-rate` records as that named pass. It does not become a rate.

## Level 3 — no rate field

`PassRecord` carries `name` and `limit`. `refuse_rate_field` always refuses.

## Level 4 — what a recorded pass does not prove

A recorded shared-GPU pass does not prove an exclusive window. A recorded layout name does not prove drift. A matching tip does not prove a safety certificate.

## For agents

1. Name the limit before recording a pass.
2. On an empty limit, emit no pass.
3. Record `shared-gpu-not-a-rate` only as that named pass.
4. Do not emit a rate field.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
