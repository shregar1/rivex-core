use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DataContentType;

impl DataContentType {
    pub const JSON: &str = "application/json";
    pub const JSON_LD: &str = "application/ld+json";
    pub const NDJSON: &str = "application/x-ndjson";
    pub const XML: &str = "application/xml";
    pub const YAML: &str = "application/yaml";
    pub const TOML: &str = "application/toml";
    pub const CSV: &str = "text/csv";
    pub const TSV: &str = "text/tab-separated-values";
    pub const PROTOBUF: &str = "application/protobuf";
    pub const AVRO: &str = "application/avro";
    pub const MESSAGEPACK: &str = "application/msgpack";
    pub const CBOR: &str = "application/cbor";
    pub const BSON: &str = "application/bson";
    pub const PARQUET: &str = "application/vnd.apache.parquet";
    pub const SQLITE: &str = "application/vnd.sqlite3";
    pub const SQL: &str = "application/sql";
    pub const GEOJSON: &str = "application/geo+json";
    pub const KML: &str = "application/vnd.google-earth.kml+xml";
    pub const KMZ: &str = "application/vnd.google-earth.kmz";
}

impl ConstantTrait for DataContentType {
    fn kind(&self) -> &'static str {
        "DataContentType"
    }
}


impl MimeConstantTrait for DataContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_content_types() {
        assert!(DataContentType::JSON.starts_with("application/"));
        assert!(DataContentType::PARQUET.starts_with("application/"));
    }
}
