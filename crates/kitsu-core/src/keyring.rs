use std::collections::HashMap;

use anyhow::{Context, Result};
use secret_service::EncryptionType;
use secret_service::blocking::{Item, SecretService};
use serde_json::{Map, Value};

const KEYS_FIELD: &str = "apiKeys";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKey {
    GoogleVision,
    Deepl,
}

impl ApiKey {
    fn field(self) -> &'static str {
        match self {
            Self::GoogleVision => "googleVision",
            Self::Deepl => "deepl",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::GoogleVision => "Google Vision",
            Self::Deepl => "DeepL",
        }
    }
}

#[derive(Debug, Default)]
pub struct ApiKeys(Map<String, Value>);

impl ApiKeys {
    pub fn load(application: &str) -> Result<Self> {
        let service = connect()?;
        find(&service, application)?.map_or_else(|| Ok(Self::default()), |item| read(&item))
    }

    pub fn store(application: &str, key: ApiKey, value: &str) -> Result<()> {
        let service = connect()?;
        let item = find(&service, application)?;
        let mut keys = item.as_ref().map(read).transpose()?.unwrap_or_default();
        keys.set(key, value);

        let secret = serde_json::to_vec(&keys.0)?;
        match item {
            Some(item) => item.set_secret(&secret, "text/plain")?,
            None => {
                service.get_default_collection()?.create_item(
                    &format!("{application} Safe Storage"),
                    HashMap::from([("application", application)]),
                    &secret,
                    false,
                    "text/plain",
                )?;
            }
        }
        Ok(())
    }

    pub fn get(&self, key: ApiKey) -> Option<&str> {
        self.0
            .get(KEYS_FIELD)?
            .get(key.field())?
            .as_str()
            .filter(|value| !value.is_empty())
    }

    pub fn require(&self, key: ApiKey) -> Result<&str> {
        self.get(key)
            .with_context(|| format!("{} API key is not set", key.title()))
    }

    fn set(&mut self, key: ApiKey, value: &str) {
        let keys = self.0.entry(KEYS_FIELD).or_insert_with(|| Value::Null);
        if !keys.is_object() {
            *keys = Value::Object(Map::new());
        }
        keys[key.field()] = value.into();
    }
}

fn connect() -> Result<SecretService<'static>> {
    SecretService::connect(EncryptionType::Dh).context("cannot reach the keyring")
}

fn find<'a>(service: &'a SecretService<'_>, application: &'a str) -> Result<Option<Item<'a>>> {
    let found = service.search_items(HashMap::from([("application", application)]))?;
    let Some(item) = found.unlocked.into_iter().chain(found.locked).next() else {
        return Ok(None);
    };
    item.ensure_unlocked()
        .or_else(|_| item.unlock())
        .context("the keyring is locked")?;
    Ok(Some(item))
}

fn read(item: &Item) -> Result<ApiKeys> {
    serde_json::from_slice(&item.get_secret()?)
        .map(ApiKeys)
        .context("the keyring entry is not a JSON object")
}
