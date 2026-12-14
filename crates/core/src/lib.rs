//! Shared HardwareMon engine foundation.
#![forbid(unsafe_code)]

pub mod telemetry;

/// Product name shared by development entry points.
pub const PRODUCT_NAME: &str = "HardwareMon";

#[cfg(test)]
mod tests {
    use super::PRODUCT_NAME;

    #[test]
    fn product_name_is_stable() {
        assert_eq!(PRODUCT_NAME, "HardwareMon");
    }
}
