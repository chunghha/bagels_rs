use bagels_rs::validators::{ValidationError, validate_amount, validate_date, validate_frequency};

/// Test: Valid ISO 8601 dates pass validation
#[test]
fn test_validate_date_valid() {
    assert!(validate_date("2025-01-15").is_ok());
    assert!(validate_date("2024-12-31").is_ok());
    assert!(validate_date("2000-01-01").is_ok());
}

/// Test: Invalid date formats fail validation
#[test]
fn test_validate_date_invalid_format() {
    assert!(validate_date("01/15/2025").is_err());
    assert!(validate_date("2025-1-15").is_err());
    assert!(validate_date("2025-01-5").is_err());
    assert!(validate_date("2025-13-01").is_err());
    assert!(validate_date("2025-01-32").is_err());
    assert!(validate_date("invalid").is_err());
    assert!(validate_date("").is_err());
}

/// Test: Valid amounts pass validation
#[test]
fn test_validate_amount_valid() {
    assert!(validate_amount("100.00").is_ok());
    assert!(validate_amount("0.01").is_ok());
    assert!(validate_amount("999999.99").is_ok());
    assert!(validate_amount("50").is_ok());
    assert!(validate_amount("50.5").is_ok());
}

/// Test: Invalid amounts fail validation
#[test]
fn test_validate_amount_invalid() {
    assert!(validate_amount("").is_err());
    assert!(validate_amount("abc").is_err());
    assert!(validate_amount("-50.00").is_err());
    assert!(validate_amount("50.999").is_err()); // More than 2 decimal places
    assert!(validate_amount("100.0000").is_err());
}

/// Test: Valid frequencies pass validation
#[test]
fn test_validate_frequency_valid() {
    assert!(validate_frequency("daily").is_ok());
    assert!(validate_frequency("weekly").is_ok());
    assert!(validate_frequency("monthly").is_ok());
    assert!(validate_frequency("yearly").is_ok());
}

/// Test: Invalid frequencies fail validation
#[test]
fn test_validate_frequency_invalid() {
    assert!(validate_frequency("").is_err());
    assert!(validate_frequency("biweekly").is_err());
    assert!(validate_frequency("annually").is_err());
    assert!(validate_frequency("DAILY").is_err()); // Case sensitive
    assert!(validate_frequency("invalid").is_err());
}

/// Test: ValidationError can be displayed
#[test]
fn test_validation_error_display() {
    let err = ValidationError::InvalidDate("bad date".to_string());
    let display = format!("{}", err);
    assert!(!display.is_empty());
}
