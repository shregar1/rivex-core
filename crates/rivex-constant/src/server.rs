use crate::abstraction::ConstantTrait;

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
