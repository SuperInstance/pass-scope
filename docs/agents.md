# pass-scope agent contract

## Call

- `record_pass(name, limit) -> Result<PassRecord, PassError>`
- `refuse_rate_field(pass, rate) -> Result<(), PassError>`
- `is_shared_gpu_named_pass(pass) -> bool`
- `SHARED_GPU_NOT_A_RATE` is `shared-gpu-not-a-rate`
- `LAYOUT_NAME_NOT_A_DRIFT` is `layout-name-not-a-drift`
- `MATCHING_TIP_NOT_A_CERTIFICATE` is `matching-tip-not-a-certificate`

## Success

`Ok(PassRecord)` means the pass named a non-empty limit. The record has `name` and `limit`. It has no rate field.

A pass that names `shared-gpu-not-a-rate` is recorded only as that named pass.

## Failure

| Error | Meaning |
|---|---|
| `PassError::EmptyName` | the pass name was empty |
| `PassError::EmptyLimit` | the pass named no limit |
| `PassError::SharedGpuPassMustKeepNamedLimit` | a shared-GPU pass was rewritten as another limit |
| `PassError::RateFieldRefused` | a rate field was requested |

On any error, emit no pass.

## Invariants

- A pass names a limit.
- An empty limit refuses.
- `shared-gpu-not-a-rate` stays that named pass.
- The record has no rate field.
- This crate does not kill GPU holders.

## Out of scope

GPU snapshots, killing holders, measuring a rate, layout hashing, tip packing, and any exclusive NVFP4 window.

## Does not prove

A recorded pass does not prove a rate.

A shared GPU pass does not prove an exclusive window.

A layout name does not prove a drift figure.

A matching tip does not prove a safety certificate.
