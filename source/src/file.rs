use std::{fs::File, io::Write};

use super::SourceDownloader;

pub struct FileDownloader {
    destination: String,
    url: String,
}

impl FileDownloader {
    pub fn new(url: &str, destination: &str) -> Self {
        FileDownloader {
            destination: destination.to_owned(),
            url: url.to_owned(),
        }
    }
}

impl SourceDownloader for FileDownloader {
    async fn download(&self) -> anyhow::Result<()> {
        let bytes = reqwest::get(&self.url).await?.bytes().await?;

        let mut file = File::create(&self.destination)?;
        file.write_all(bytes.as_ref())?;

        file.flush()?;

        Ok(())
    }
}
