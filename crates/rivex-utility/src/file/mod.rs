//! File-type utility abstractions.

pub mod abstraction;
pub mod audio;
pub mod content_type;
pub mod html;
pub mod image;
pub mod json;
pub mod text;
pub mod video;
pub mod xml;
pub mod yaml;

pub use abstraction::FileTypeTrait;
pub use audio::AudioUtil;
pub use content_type::ContentType;
pub use html::HtmlUtil;
pub use image::ImageUtil;
pub use json::JsonUtil;
pub use text::TextUtil;
pub use video::VideoUtil;
pub use xml::XmlUtil;
pub use yaml::YamlUtil;
