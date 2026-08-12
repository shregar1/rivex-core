use crate::abstraction::ConstantTrait;

pub struct ResponseCookie;

impl ResponseCookie {

    pub const SET_COOKIE: &str = "set-cookie";

}

impl ConstantTrait for ResponseCookie {
    fn kind(&self) -> &'static str {
        "ResponseCookie"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cookie() {
        assert_eq!(ResponseCookie::SET_COOKIE, "set-cookie");
    }

}
