use serde_json::{Value, json};

use super::RepositoryData;

pub const INDEX_SCHEMA_URL: &str = "https://luna.linwood.dev/schemas/index-v1.schema.json";

pub fn index_schema() -> Value {
    let mut schema = json!(schemars::schema_for!(RepositoryData));
    if let Some(object) = schema.as_object_mut() {
        object.insert("$id".to_string(), json!(INDEX_SCHEMA_URL));
        object.insert("title".to_string(), json!("Luna index v1"));
    }
    if let Some(file_version) = schema
        .pointer_mut("/properties/file_version")
        .and_then(Value::as_object_mut)
    {
        file_version.insert("const".to_string(), json!(1));
    }
    let key = "[a-z0-9](?:[a-z0-9-]*[a-z0-9])?";
    let id = json!({"pattern": format!("^{key}$")});
    schema["properties"]["collections"]["propertyNames"] = id.clone();
    schema["$defs"]["Collection"]["properties"]["types"]["propertyNames"] = id;
    let kind = &mut schema["$defs"]["AssetType"]["properties"];
    kind["format"]["pattern"] = json!(format!(r"^{key}(?:\.{key})+$"));
    kind["categories"]["uniqueItems"] = json!(true);
    let asset = &mut schema["$defs"]["Asset"];
    // Missing and null both mean unclassified. Otherwise both keys must be set.
    asset["oneOf"] = json!([
        {"properties": {"collection": {"type": "null"}, "type": {"type": "null"}}},
        {"required": ["collection", "type"], "properties": {
            "collection": {"type": "string", "pattern": format!("^{key}$")},
            "type": {"type": "string", "pattern": format!("^{key}$")}
        }}
    ]);
    schema
}

pub fn index_schema_pretty() -> serde_json::Result<String> {
    serde_json::to_string_pretty(&index_schema())
}
