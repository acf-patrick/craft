#![allow(async_fn_in_trait)]

use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use self::{file::FileDownloader, git::Git};

mod file;
mod git;

pub trait SourceDownloader {
    async fn download(&self) -> anyhow::Result<()>;
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Git,
    File,
}

#[derive(Serialize, Deserialize)]
pub struct Source {
    #[serde(rename = "type")]
    source_type: SourceType,

    url: String,

    #[serde(default)]
    recursive: bool,
}

impl Source {
    pub fn new(source: Value) -> Result<Self> {
        if let Value::Mapping(source) = source {
            let recursive_specified = source.get("recursive").is_some();
            let source: Source = serde_yaml::from_value(Value::Mapping(source))?;

            if recursive_specified && source.source_type != SourceType::Git {
                eprintln!(
                    "{} {}",
                    "⚠ recursive".purple(),
                    "is useless on non-git source".bold()
                );
            }

            Ok(source)
        } else {
            Err(anyhow!(
                "{} {}",
                "source".bold(),
                "field must be a mapping".red()
            ))
        }
    }

    async fn run<T: SourceDownloader>(&self, source_downloader: T) -> Result<()> {
        // might add extra-operation here
        source_downloader.download().await
    }

    pub async fn pull(&self, destination: &str) -> Result<()> {
        match self.source_type {
            SourceType::Git => {
                let git = Git::new(&self.url, destination, self.recursive);
                self.run(git).await?;
            }
            SourceType::File => {
                let file = FileDownloader::new(&self.url, destination);
                self.run(file).await?;
            }
        }

        Ok(())
    }
}
