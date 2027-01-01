/// Returns a bounded page size or the supplied default.
pub fn bounded_limit(requested: Option<u32>, default: u32, maximum: u32) -> u32 {
    requested.unwrap_or(default).clamp(1, maximum)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_limit_is_bounded() {
        assert_eq!(bounded_limit(Some(0), 20, 100), 1);
        assert_eq!(bounded_limit(Some(500), 20, 100), 100);
        assert_eq!(bounded_limit(None, 20, 100), 20);
    }
}
