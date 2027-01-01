# pass-scope guide

## Why a pass names a limit

A sitting can observe a shared GPU, a packing layout, or a matching tip. Those observations are not rates, drift figures, or safety certificates. A pass record that omits the named limit can be read as a stronger claim than the sitting made.

## Named limits

| Limit | Meaning |
|---|---|
| `shared-gpu-not-a-rate` | a shared GPU pass is not a rate |
| `layout-name-not-a-drift` | a layout name is not a drift figure |
| `matching-tip-not-a-certificate` | a matching tip is not a safety certificate |

Other non-empty limits may be recorded. An empty limit refuses.

## Shared GPU pass

A pass that names `shared-gpu-not-a-rate` is recorded only as that named pass. The crate does not convert that pass into a numeric rate. `refuse_rate_field` always refuses.

## Record shape

```text
PassRecord { name, limit }
```

There is no rate field.

## What this crate does not do

It does not snapshot the GPU, does not kill holders, and does not measure a rate.
