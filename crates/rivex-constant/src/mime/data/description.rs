use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DataDescription;

impl DataDescription {
    pub const JSON: &str = "JavaScript Object Notation — lightweight text-based data interchange format.";
    pub const JSON_LD: &str = "JSON-Linked Data — JSON extension for encoding linked data.";
    pub const NDJSON: &str = "Newline-Delimited JSON — streaming format with one JSON value per line.";
    pub const XML: &str = "Extensible Markup Language — structured data format used for interchange.";
    pub const YAML: &str = "YAML Ain't Markup Language — human-readable data serialization format.";
    pub const TOML: &str = "Tom's Obvious Minimal Language — minimal config file format.";
    pub const CSV: &str = "Comma-Separated Values — tabular text format for spreadsheets and data export.";
    pub const TSV: &str = "Tab-Separated Values — tabular format using tabs as delimiters.";
    pub const PROTOBUF: &str = "Protocol Buffers — Google's compact binary serialization format.";
    pub const AVRO: &str = "Apache Avro — schema-based binary data serialization system.";
    pub const MESSAGEPACK: &str = "MessagePack — compact binary serialization similar to JSON but smaller.";
    pub const CBOR: &str = "Concise Binary Object Representation — IETF binary data format inspired by JSON.";
    pub const BSON: &str = "Binary JSON — binary-encoded serialization used by MongoDB.";
    pub const PARQUET: &str = "Apache Parquet — columnar storage format for nested data.";
    pub const SQLITE: &str = "SQLite database — self-contained relational database file.";
    pub const SQL: &str = "SQL script — database schema or query file.";
    pub const GEOJSON: &str = "GeoJSON — geographic data interchange format based on JSON.";
}

impl ConstantTrait for DataDescription {
    fn kind(&self) -> &'static str {
        "DataDescription"
    }
}


impl MimeConstantTrait for DataDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!DataDescription::JSON.is_empty());
        assert!(!DataDescription::PROTOBUF.is_empty());
    }
}
