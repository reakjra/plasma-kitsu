use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::Translator;
use super::http::post_json;
use crate::keyring::{ApiKey, ApiKeys};

const DEEPL_BATCH: usize = 50;
const DEEPL_FREE_SUFFIX: &str = ":fx";
const TRANS_WORKERS: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Deepl,
    #[default]
    Trans,
}

#[derive(Deserialize)]
struct DeeplReply {
    translations: Vec<DeeplTranslation>,
}

#[derive(Deserialize)]
struct DeeplTranslation {
    text: String,
}

impl Translator {
    pub(super) fn translate_texts(&self, texts: &[&str], keys: &ApiKeys) -> Result<Vec<String>> {
        match self.engine {
            Engine::Deepl => self.deepl(texts, keys.require(ApiKey::Deepl)?),
            Engine::Trans => self.trans(texts),
        }
    }

    fn deepl(&self, texts: &[&str], key: &str) -> Result<Vec<String>> {
        let host = if key.ends_with(DEEPL_FREE_SUFFIX) {
            "api-free.deepl.com"
        } else {
            "api.deepl.com"
        };
        let mut translations = Vec::with_capacity(texts.len());
        for batch in texts.chunks(DEEPL_BATCH) {
            let mut body = json!({
                "text": batch,
                "target_lang": self.target_language.to_uppercase(),
            });
            if let Some(source) = self.source_hint() {
                body["source_lang"] = source.to_uppercase().into();
            }
            let reply: DeeplReply = post_json(
                "DeepL",
                &format!("https://{host}/v2/translate"),
                ("Authorization", &format!("DeepL-Auth-Key {key}")),
                &body,
            )?;
            ensure!(
                reply.translations.len() == batch.len(),
                "DeepL skipped some of the text"
            );
            translations.extend(reply.translations.into_iter().map(|found| found.text));
        }
        Ok(translations)
    }

    fn trans(&self, texts: &[&str]) -> Result<Vec<String>> {
        let next = AtomicUsize::new(0);
        let mut translations = thread::scope(|scope| {
            let workers: Vec<_> = (0..texts.len().min(TRANS_WORKERS))
                .map(|_| {
                    scope.spawn(|| {
                        let mut done = Vec::new();
                        while let Some(text) = texts.get(next.fetch_add(1, Ordering::Relaxed)) {
                            done.push((*text, self.trans_one(text)?));
                        }
                        Ok(done)
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| {
                    worker
                        .join()
                        .map_err(|_| anyhow!("translation worker panicked"))?
                })
                .collect::<Result<Vec<_>>>()
        })?
        .concat();

        texts
            .iter()
            .map(|text| {
                let position = translations
                    .iter()
                    .position(|(original, _)| original == text)
                    .context("trans skipped some of the text")?;
                Ok(translations.swap_remove(position).1)
            })
            .collect()
    }

    fn trans_one(&self, text: &str) -> Result<String> {
        let mut command = Command::new("trans");
        command
            .args(["-brief", "-no-bidi", "-engine", &self.trans_engine])
            .args(["-target", &self.target_language.to_lowercase()]);
        if let Some(source) = self.source_hint() {
            command.args(["-source", &source.to_lowercase()]);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("cannot run trans")?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        ensure!(
            output.status.success(),
            "trans failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}
