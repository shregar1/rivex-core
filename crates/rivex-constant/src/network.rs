use super::abstraction::ConstantTrait;

pub struct Network;

impl Network {
    pub const MIN_PORT: u16 = 1;
    pub const DEFAULT_PORT: u16 = 8080;
    pub const MAX_PORT: u16 = 65535;

    pub const DEFAULT_PORT_TLS: u16 = 8443;

    pub const DEFAULT_HOST: &str = "0.0.0.0";
    pub const DEFAULT_LOOPBACK: &str = "127.0.0.1";

    pub const DEFAULT_KEEPALIVE: bool = true;
    pub const DEFAULT_TCP_NODELAY: bool = true;

    pub const MIN_TCP_KEEPALIVE_SECS: u64 = 1;
    pub const DEFAULT_TCP_KEEPALIVE_SECS: u64 = 60;
    pub const MAX_TCP_KEEPALIVE_SECS: u64 = 7200;
}

impl ConstantTrait for Network {
    fn kind(&self) -> &'static str {
        "Network"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_port_bounds_ordered() {
        assert!(Network::MIN_PORT <= Network::DEFAULT_PORT);
        assert!(Network::DEFAULT_PORT <= Network::MAX_PORT);
    }

    #[test]
    fn test_tcp_keepalive_bounds_ordered() {
        assert!(Network::MIN_TCP_KEEPALIVE_SECS <= Network::DEFAULT_TCP_KEEPALIVE_SECS);
        assert!(Network::DEFAULT_TCP_KEEPALIVE_SECS <= Network::MAX_TCP_KEEPALIVE_SECS);
    }
}
