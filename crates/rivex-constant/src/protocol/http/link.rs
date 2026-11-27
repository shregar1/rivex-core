use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct LinkRelation;

impl LinkRelation {
    pub const LINK_HEADER: &str = "link";
    pub const NEXT: &str = "next";
    pub const PREV: &str = "prev";
    pub const FIRST: &str = "first";
    pub const LAST: &str = "last";
    pub const ALTERNATE: &str = "alternate";
    pub const CANONICAL: &str = "canonical";
    pub const PRELOAD: &str = "preload";
    pub const SELF: &str = "self";
    pub const EDIT: &str = "edit";
    pub const SEARCH: &str = "search";
}

impl ConstantTrait for LinkRelation {
    fn kind(&self) -> &'static str {
        "LinkRelation"
    }
}

impl HTTPConstantTrait for LinkRelation {
    fn http_kind(&self) -> &'static str {
        "link"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_header() {
        assert_eq!(LinkRelation::LINK_HEADER, "link");
    }

    #[test]
    fn test_pagination_relations() {
        assert_eq!(LinkRelation::NEXT, "next");
        assert_eq!(LinkRelation::PREV, "prev");
        assert_eq!(LinkRelation::FIRST, "first");
        assert_eq!(LinkRelation::LAST, "last");
    }

    #[test]
    fn test_misc_relations() {
        assert_eq!(LinkRelation::ALTERNATE, "alternate");
        assert_eq!(LinkRelation::CANONICAL, "canonical");
        assert_eq!(LinkRelation::PRELOAD, "preload");
    }
}