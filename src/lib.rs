//! Refuse a pass record that names no limit.
//!
//! A shared GPU pass is not a rate. A layout name is not a drift figure.
//! A matching tip is not a safety certificate. This crate records a pass
//! only when the caller names the limit. A pass that names
//! `shared-gpu-not-a-rate` may be recorded only as that named pass.
//! The record has no rate field.
//!
//! ```
//! use pass_scope::{record_pass, SHARED_GPU_NOT_A_RATE};
//!
//! let pass = record_pass("shared-gpu-observe", SHARED_GPU_NOT_A_RATE).unwrap();
//! assert_eq!(pass.limit, SHARED_GPU_NOT_A_RATE);
//! assert!(record_pass("shared-gpu-observe", "").is_err());
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Named limit: a shared GPU pass is not a rate.
pub const SHARED_GPU_NOT_A_RATE: &str = "shared-gpu-not-a-rate";
/// Named limit: a layout name is not a drift figure.
pub const LAYOUT_NAME_NOT_A_DRIFT: &str = "layout-name-not-a-drift";
/// Named limit: a matching tip is not a safety certificate.
pub const MATCHING_TIP_NOT_A_CERTIFICATE: &str = "matching-tip-not-a-certificate";

/// One recorded pass. The limit is required. There is no rate field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassRecord {
    pub name: String,
    pub limit: String,
}

/// Why a pass was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassError {
    EmptyName,
    EmptyLimit,
    SharedGpuPassMustKeepNamedLimit { found: String },
    RateFieldRefused,
}

impl fmt::Display for PassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PassError::EmptyName => write!(f, "pass name is empty"),
            PassError::EmptyLimit => write!(f, "pass names no limit"),
            PassError::SharedGpuPassMustKeepNamedLimit { found } => {
                write!(
                    f,
                    "shared GPU pass may be recorded only as {SHARED_GPU_NOT_A_RATE}, found {found}"
                )
            }
            PassError::RateFieldRefused => write!(f, "pass record has no rate field"),
        }
    }
}

impl std::error::Error for PassError {}

/// Record a pass that names a limit.
///
/// An empty limit refuses. A pass whose name is `shared-gpu-not-a-rate`,
/// or whose limit is that name, may be recorded only as that named pass.
pub fn record_pass(name: &str, limit: &str) -> Result<PassRecord, PassError> {
    let name = name.trim();
    let limit = limit.trim();
    if name.is_empty() {
        return Err(PassError::EmptyName);
    }
    if limit.is_empty() {
        return Err(PassError::EmptyLimit);
    }
    if name == SHARED_GPU_NOT_A_RATE && limit != SHARED_GPU_NOT_A_RATE {
        return Err(PassError::SharedGpuPassMustKeepNamedLimit {
            found: limit.to_string(),
        });
    }
    if limit == SHARED_GPU_NOT_A_RATE {
        return Ok(PassRecord {
            name: name.to_string(),
            limit: SHARED_GPU_NOT_A_RATE.to_string(),
        });
    }
    Ok(PassRecord {
        name: name.to_string(),
        limit: limit.to_string(),
    })
}

/// A pass record has no rate field. Any attempt to attach a rate refuses.
pub fn refuse_rate_field(_pass: &PassRecord, _rate: &str) -> Result<(), PassError> {
    Err(PassError::RateFieldRefused)
}

/// True when the recorded pass is the named shared-GPU limit and nothing else.
pub fn is_shared_gpu_named_pass(pass: &PassRecord) -> bool {
    pass.limit == SHARED_GPU_NOT_A_RATE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_limit_refuses() {
        assert_eq!(record_pass("observe", ""), Err(PassError::EmptyLimit));
        assert_eq!(record_pass("observe", "   "), Err(PassError::EmptyLimit));
    }

    #[test]
    fn shared_gpu_limit_records_only_as_that_named_pass() {
        let pass = record_pass("gpu-observe", SHARED_GPU_NOT_A_RATE).unwrap();
        assert_eq!(pass.limit, SHARED_GPU_NOT_A_RATE);
        assert!(is_shared_gpu_named_pass(&pass));
        let debug = format!("{pass:?}");
        assert!(!debug.contains("rate_value"));
        assert!(!debug.contains("tok"));
    }

    #[test]
    fn attaching_a_rate_refuses() {
        let pass = record_pass("gpu-observe", SHARED_GPU_NOT_A_RATE).unwrap();
        assert_eq!(
            refuse_rate_field(&pass, "12.0"),
            Err(PassError::RateFieldRefused)
        );
    }

    #[test]
    fn named_shared_gpu_pass_cannot_take_another_limit() {
        assert_eq!(
            record_pass(SHARED_GPU_NOT_A_RATE, "exclusive-window"),
            Err(PassError::SharedGpuPassMustKeepNamedLimit {
                found: "exclusive-window".into(),
            })
        );
    }

    #[test]
    fn other_named_limits_record() {
        let pass = record_pass("layout-check", LAYOUT_NAME_NOT_A_DRIFT).unwrap();
        assert_eq!(pass.limit, LAYOUT_NAME_NOT_A_DRIFT);
        assert!(!is_shared_gpu_named_pass(&pass));
    }
}
