use super::SourceDownloader;
use git2::Repository;

/// Source downloader for git vendor
pub struct Git {
    destination: String,
    url: String,
    recursive: bool,
}

impl Git {
    pub fn new(url: &str, destination: &str, recursive: bool) -> Self {
        Self {
            destination: destination.to_owned(),
            url: url.to_owned(),
            recursive,
        }
    }
}

impl SourceDownloader for Git {
    async fn download(&self) -> anyhow::Result<()> {
        if self.recursive {
            Repository::clone_recurse(&self.url, &self.destination)?;
        } else {
            Repository::clone(&self.url, &self.destination)?;
        }

        Ok(())
    }
}
