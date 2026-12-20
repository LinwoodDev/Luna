pub mod asset;
pub mod schema;
pub mod validation;

use std::collections::{BTreeMap, HashMap};

use asset::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An image location relative to the registry root, or an HTTP(S) URL.
#[derive(Debug, Serialize, JsonSchema, Clone)]
#[schemars(extend(
    "if" = {"properties": {"url": {"pattern": "^https?://"}}},
    "then" = {"required": ["sha256"], "properties": {"sha256": {"type": "string"}}}
))]
pub struct Resource {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^[a-fA-F0-9]{64}$"))]
    pub sha256: Option<String>,
}

impl<'de> Deserialize<'de> for Resource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged, deny_unknown_fields)]
        enum Input {
            Legacy(String),
            Object {
                #[serde(alias = "path")]
                url: String,
                sha256: Option<String>,
            },
        }
        Ok(match Input::deserialize(deserializer)? {
            Input::Legacy(url) => Self { url, sha256: None },
            Input::Object { url, sha256 } => Self { url, sha256 },
        })
    }
}

pub fn is_remote(location: &str) -> bool {
    location.starts_with("https://") || location.starts_with("http://")
}

const FILE_VERSION: u8 = 1;

pub trait Named {
    fn name(&self) -> &str;
}

#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone)]
pub struct RepositoryData {
    pub assets: Vec<Asset>,
    pub authors: Vec<Author>,
    #[serde(flatten)]
    pub info: RepositoryInfo,
    pub file_version: u8,
}

impl Default for RepositoryData {
    fn default() -> Self {
        Self {
            assets: Default::default(),
            authors: Default::default(),
            info: Default::default(),
            file_version: FILE_VERSION,
        }
    }
}

impl Named for RepositoryData {
    fn name(&self) -> &str {
        &self.info.name
    }
}

#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct AssetType {
    pub name: String,
    /// Repository-independent format identifier understood by importing apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct Collection {
    pub name: String,
    #[serde(default)]
    pub types: BTreeMap<String, AssetType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Resource>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct RepositoryInfo {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub collections: BTreeMap<String, Collection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(alias = "logo_url")]
    pub logo: Option<Resource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    pub name: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub exclude_categories: Vec<String>,
    pub imprint: Option<String>,
    pub privacy: Option<String>,
    #[serde(default)]
    pub links: HashMap<String, String>,
    #[serde(default)]
    pub navbar_links: HashMap<String, String>,
}

impl Named for RepositoryInfo {
    fn name(&self) -> &str {
        &self.name
    }
}

impl RepositoryData {
    pub fn new() -> RepositoryData {
        Self::default()
    }
    pub fn from_index(data: &str) -> Result<RepositoryData, serde_json::Error> {
        serde_json::from_str(data)
    }

    pub fn to_index(&self) -> serde_json::Result<String> {
        serde_json::to_string(&self)
    }

    /// Resolve the declared format without relying on collection or type labels.
    pub fn asset_format(&self, asset: &Asset) -> Option<&str> {
        let collection = self.info.collections.get(asset.collection.as_ref()?)?;
        collection
            .types
            .get(asset.asset_type.as_ref()?)?
            .format
            .as_deref()
    }

    pub fn validate(&self) -> Result<(), validation::ValidationErrors> {
        validation::validate_repository(self)
    }
}
