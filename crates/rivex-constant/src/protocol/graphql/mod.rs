pub mod abstraction;
pub mod default;
pub mod description;
pub mod method;
pub mod request;
pub mod response;
pub mod status;

pub use abstraction::GraphQlConstantTrait;
pub use default::GraphQlDefault;
pub use description::GraphQlDescription;
pub use method::GraphQlMethod;
pub use request::abstraction::GraphQlRequestConstantTrait;
pub use request::entity::GraphQlRequestEntity;
pub use request::header::GraphQlRequestHeader;
pub use response::abstraction::GraphQlResponseConstantTrait;
pub use response::entity::GraphQlResponseEntity;
pub use response::header::GraphQlResponseHeader;
pub use status::abstraction::GraphQlStatusConstantTrait;
pub use status::code::GraphQlStatusCode;
pub use status::description::GraphQlStatusDescription;
pub use status::label::GraphQlStatusLabel;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("graphql";
    GraphQlDefault, GraphQlDescription, GraphQlMethod, GraphQlRequestEntity,
    GraphQlRequestHeader, GraphQlResponseEntity, GraphQlResponseHeader, GraphQlStatusCode,
    GraphQlStatusDescription, GraphQlStatusLabel,
);
