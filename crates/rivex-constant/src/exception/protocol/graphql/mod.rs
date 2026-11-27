pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::GraphQlExceptionConstantTrait;
pub use code::GraphQlExceptionCode;
pub use description::GraphQlExceptionDescription;
pub use label::GraphQlExceptionLabel;
pub use message::GraphQlExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("graphql";
    GraphQlExceptionCode, GraphQlExceptionDescription, GraphQlExceptionLabel,
    GraphQlExceptionMessage,
);
