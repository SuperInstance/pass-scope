use pass_scope::{
    is_shared_gpu_named_pass, record_pass, refuse_rate_field, PassError, PassRecord,
    LAYOUT_NAME_NOT_A_DRIFT, MATCHING_TIP_NOT_A_CERTIFICATE, SHARED_GPU_NOT_A_RATE,
};

/// First falsifier: a pass with an empty limit refuses.
#[test]
fn pass_with_empty_limit_refuses() {
    assert_eq!(
        record_pass("shared-gpu-observe", ""),
        Err(PassError::EmptyLimit)
    );
}

/// A pass that names `shared-gpu-not-a-rate` may be recorded as that named pass only.
#[test]
fn shared_gpu_not_a_rate_records_only_as_that_named_pass() {
    let pass = record_pass("contended-observe", SHARED_GPU_NOT_A_RATE).unwrap();
    assert_eq!(
        pass,
        PassRecord {
            name: "contended-observe".into(),
            limit: SHARED_GPU_NOT_A_RATE.into(),
        }
    );
    assert!(is_shared_gpu_named_pass(&pass));
    assert_eq!(
        refuse_rate_field(&pass, "97"),
        Err(PassError::RateFieldRefused)
    );
}

#[test]
fn shared_gpu_pass_name_cannot_be_rewritten_as_a_rate_limit() {
    assert!(record_pass(SHARED_GPU_NOT_A_RATE, "tok-per-s").is_err());
    let pass = record_pass(SHARED_GPU_NOT_A_RATE, SHARED_GPU_NOT_A_RATE).unwrap();
    assert_eq!(pass.limit, SHARED_GPU_NOT_A_RATE);
}

#[test]
fn recorded_pass_debug_has_no_rate_field() {
    let pass = record_pass("observe", SHARED_GPU_NOT_A_RATE).unwrap();
    let text = format!("{pass:?}");
    assert!(!text.to_ascii_lowercase().contains("rate_value"));
    assert!(!text.contains("tok/s"));
    assert!(!text.contains("gflops"));
    assert!(text.contains(SHARED_GPU_NOT_A_RATE));
}

#[test]
fn layout_name_limit_is_not_a_drift_figure() {
    let pass = record_pass("layout-check", LAYOUT_NAME_NOT_A_DRIFT).unwrap();
    assert_eq!(pass.limit, LAYOUT_NAME_NOT_A_DRIFT);
    assert!(!is_shared_gpu_named_pass(&pass));
}

#[test]
fn matching_tip_limit_is_not_a_certificate() {
    let pass = record_pass("tip-check", MATCHING_TIP_NOT_A_CERTIFICATE).unwrap();
    assert_eq!(pass.limit, MATCHING_TIP_NOT_A_CERTIFICATE);
}

#[test]
fn empty_name_refuses() {
    assert_eq!(
        record_pass("", SHARED_GPU_NOT_A_RATE),
        Err(PassError::EmptyName)
    );
}

#[test]
fn whitespace_limit_refuses() {
    assert_eq!(record_pass("observe", "\t"), Err(PassError::EmptyLimit));
}

#[test]
fn refuse_rate_field_never_succeeds() {
    let pass = record_pass("observe", LAYOUT_NAME_NOT_A_DRIFT).unwrap();
    assert!(refuse_rate_field(&pass, "").is_err());
    assert!(refuse_rate_field(&pass, "1.0").is_err());
}
