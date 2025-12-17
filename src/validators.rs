use std::fmt;

/// Validation error types
#[derive(Debug, Clone)]
#[allow(clippy::enum_variant_names)]
pub enum ValidationError {
    InvalidDate(String),
    InvalidAmount(String),
    #[allow(dead_code)]
    InvalidFrequency(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::InvalidDate(msg) => write!(f, "Invalid date: {}", msg),
            ValidationError::InvalidAmount(msg) => write!(f, "Invalid amount: {}", msg),
            ValidationError::InvalidFrequency(msg) => write!(f, "Invalid frequency: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}

pub type ValidationResult<T> = Result<T, ValidationError>;

/// Validate date in ISO 8601 format (YYYY-MM-DD)
pub fn validate_date(date: &str) -> ValidationResult<()> {
    if date.is_empty() {
        return Err(ValidationError::InvalidDate(
            "date cannot be empty".to_string(),
        ));
    }

    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return Err(ValidationError::InvalidDate(format!(
            "expected YYYY-MM-DD format, got '{}'",
            date
        )));
    }

    // Validate format: YYYY-MM-DD (4-2-2 digits)
    if parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err(ValidationError::InvalidDate(format!(
            "expected YYYY-MM-DD format, got '{}'",
            date
        )));
    }

    // Parse year
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| ValidationError::InvalidDate(format!("invalid year: '{}'", parts[0])))?;
    if !(1900..=2100).contains(&year) {
        return Err(ValidationError::InvalidDate(format!(
            "year out of range: {}",
            year
        )));
    }

    // Parse month
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| ValidationError::InvalidDate(format!("invalid month: '{}'", parts[1])))?;
    if !(1..=12).contains(&month) {
        return Err(ValidationError::InvalidDate(format!(
            "month out of range: {}",
            month
        )));
    }

    // Parse day
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| ValidationError::InvalidDate(format!("invalid day: '{}'", parts[2])))?;

    // Simple day validation (not accounting for leap years)
    let days_in_month = match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };

    if day < 1 || day > days_in_month {
        return Err(ValidationError::InvalidDate(format!(
            "day out of range for month: {}",
            day
        )));
    }

    Ok(())
}

/// Validate amount (positive number with up to 2 decimal places)
/// Returns the amount in cents as i64
pub fn validate_amount(amount_str: &str) -> ValidationResult<i64> {
    if amount_str.is_empty() {
        return Err(ValidationError::InvalidAmount(
            "amount cannot be empty".to_string(),
        ));
    }

    // Check decimal places directly in string
    let decimal_parts: Vec<&str> = amount_str.split('.').collect();
    if decimal_parts.len() > 2 {
        return Err(ValidationError::InvalidAmount(
            "amount has too many decimal places (max 2)".to_string(),
        ));
    }

    if decimal_parts.len() == 2 && decimal_parts[1].len() > 2 {
        return Err(ValidationError::InvalidAmount(
            "amount has too many decimal places (max 2)".to_string(),
        ));
    }

    // Parse as f64
    let amount: f64 = amount_str.parse().map_err(|_| {
        ValidationError::InvalidAmount(format!("'{}' is not a valid number", amount_str))
    })?;

    // Check if positive
    if amount < 0.0 {
        return Err(ValidationError::InvalidAmount(
            "amount cannot be negative".to_string(),
        ));
    }

    // Convert to cents (round to nearest cent)
    let cents = (amount * 100.0).round() as i64;
    Ok(cents)
}

/// Validate template/record frequency
#[allow(dead_code)]
pub fn validate_frequency(frequency: &str) -> ValidationResult<()> {
    match frequency {
        "daily" | "weekly" | "monthly" | "yearly" => Ok(()),
        _ => Err(ValidationError::InvalidFrequency(format!(
            "'{}' is not a valid frequency (must be: daily, weekly, monthly, yearly)",
            frequency
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_amount_returns_cents() {
        assert_eq!(validate_amount("10.50").unwrap(), 1050);
        assert_eq!(validate_amount("0.01").unwrap(), 1);
        assert_eq!(validate_amount("100").unwrap(), 10000);
    }
}
