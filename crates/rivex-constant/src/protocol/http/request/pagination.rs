use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

/// Framework-wide defaults for paginated list endpoints. Callers can
/// override per-route; these are the values a framework helper or
/// test fixture uses when no override is set.
pub struct RequestPagination;

impl RequestPagination {
    pub const DEFAULT_PAGE: u32 = 1;
    pub const DEFAULT_LIMIT: u32 = 20;
    /// Hard upper bound on ``limit`` so a paginated handler never
    /// accidentally streams the whole table when a client passes
    /// ``limit=10000``.
    pub const MAX_LIMIT: u32 = 100;
    pub const DEFAULT_SORT_ORDER: &str = "DESC";
}

impl ConstantTrait for RequestPagination {
    fn kind(&self) -> &'static str {
        "RequestPagination"
    }
}

impl HTTPConstantTrait for RequestPagination {
    fn http_kind(&self) -> &'static str {
        "pagination"
    }
}

impl RequestConstantTrait for RequestPagination {
    fn request_kind(&self) -> &'static str {
        "pagination"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_defaults() {
        assert_eq!(RequestPagination::DEFAULT_PAGE, 1);
        assert_eq!(RequestPagination::DEFAULT_LIMIT, 20);
        assert_eq!(RequestPagination::MAX_LIMIT, 100);
        assert_eq!(RequestPagination::DEFAULT_SORT_ORDER, "DESC");
    }

    #[test]
    fn test_pagination_bounds_ordered() {
        assert!(RequestPagination::DEFAULT_PAGE >= 1);
        assert!(RequestPagination::DEFAULT_LIMIT <= RequestPagination::MAX_LIMIT);
    }
}
