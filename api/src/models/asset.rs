use crate::models::{Named, Resource};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use toml::value::Datetime;

// Path: content/{author}/assets/{name}/config.toml
#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct Asset {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<String>,
    pub author: String,
    pub name: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(alias = "thumbnail_url")]
    pub thumbnail: Option<Resource>,
    #[serde(alias = "preview_urls")]
    pub previews: Option<Vec<Resource>>,
    /// Newest first. The first entry is the current release.
    #[schemars(length(min = 1))]
    pub versions: Vec<Version>,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub sponsor: Option<String>,
    pub source: Option<String>,
    pub website: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct Version {
    pub name: String,
    pub changes: String,
    #[serde(default, with = "published")]
    #[schemars(with = "Option<String>")]
    pub published: Option<Datetime>,
    pub download_url: String,
    pub sha256: String,
    pub blake3: Option<String>,
}

// Keep native TOML dates and older indexes readable, but emit a string in JSON.
mod published {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use toml::value::Datetime;

    pub fn serialize<S: Serializer>(
        value: &Option<Datetime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value
            .as_ref()
            .map(ToString::to_string)
            .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Datetime>, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Date {
            Native(Datetime),
            Text(String),
        }
        Option::<Date>::deserialize(deserializer)?
            .map(|date| match date {
                Date::Native(date) => Ok(date),
                Date::Text(text) => text.parse().map_err(serde::de::Error::custom),
            })
            .transpose()
    }
}

// Path: content/{author}/config.toml
#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Default)]
pub struct Author {
    pub name: String,
    pub display_name: Option<String>,
    #[serde(alias = "avatar_url")]
    pub avatar: Option<Resource>,
    pub description: Option<String>,
    pub email: Option<String>,
    pub links: Vec<String>,
}

impl Named for Asset {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Named for Author {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Author {
    pub fn display(&self) -> String {
        self.display_name
            .clone()
            .unwrap_or_else(|| self.name.clone())
    }
}
