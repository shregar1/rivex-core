use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct Server;

impl Server {
    pub const NAME: &str = "rivex";
    pub const VERSION_HEADER: &str = "x-powered-by";
}

impl ConstantTrait for Server {
    fn kind(&self) -> &'static str {
        "Server"
    }
}

impl HTTPConstantTrait for Server {
    fn http_kind(&self) -> &'static str {
        "server"
    }
}
