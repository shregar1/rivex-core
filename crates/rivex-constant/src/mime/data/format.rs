use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DataFormat;

impl DataFormat {
    pub const JSON: &str = "json";
    pub const JSON_LD: &str = "jsonld";
    pub const JSON5: &str = "json5";
    pub const NDJSON: &str = "ndjson";
    pub const XML: &str = "xml";
    pub const YAML: &str = "yaml";
    pub const TOML: &str = "toml";
    pub const CSV: &str = "csv";
    pub const TSV: &str = "tsv";
    pub const PROTOBUF: &str = "protobuf";
    pub const AVRO: &str = "avro";
    pub const MESSAGEPACK: &str = "msgpack";
    pub const CBOR: &str = "cbor";
    pub const BSON: &str = "bson";
    pub const PARQUET: &str = "parquet";
    pub const ORC: &str = "orc";
    pub const HDF5: &str = "hdf5";
    pub const NETCDF: &str = "netcdf";
    pub const FEATHER: &str = "feather";
    pub const ARROW: &str = "arrow";
    pub const SQLITE: &str = "sqlite";
    pub const SQL: &str = "sql";
    pub const GEOJSON: &str = "geojson";
    pub const KML: &str = "kml";
    pub const KMZ: &str = "kmz";
}

impl ConstantTrait for DataFormat {
    fn kind(&self) -> &'static str {
        "DataFormat"
    }
}


impl MimeConstantTrait for DataFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_formats() {
        assert_eq!(DataFormat::JSON, "json");
        assert_eq!(DataFormat::PROTOBUF, "protobuf");
        assert_eq!(DataFormat::PARQUET, "parquet");
    }
}
