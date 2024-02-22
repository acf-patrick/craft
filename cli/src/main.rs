use anyhow::anyhow;
use owo_colors::OwoColorize;
use std::process::{Command, Stdio};

use dotenvy::dotenv;

use serde_yaml::Value;
use source::Source;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv()?;
    let _ = reqwest::get(std::env::var("PACKAGES_MANIFEST")?)
        .await?
        .text()
        .await?;

    let yaml_file = "./test.yml";
    let yaml = std::fs::File::open(yaml_file).expect(&format!("{} {}", "Unable to read ".red(), yaml_file));
    let value: Value = serde_yaml::from_reader(yaml).expect(&format!("{} : ", yaml_file.red()));

    let config = value.as_mapping().unwrap();
    let source = config.get("source").unwrap();

    let source = Source::new(source.clone())?;
    source.pull("D:/indicatif").await?;

    if let Some(setup) = config.get("setup") {
        let setup = setup.as_str().unwrap();
        let parts = setup.split("\n").filter(|line| !line.is_empty());

        for command in parts {
            println!("{command}");
            let mut parts = command.split_whitespace();
            let command = parts.next().expect("No command provided in setup");

            let output = Command::new(command)
                .args(parts.collect::<Vec<_>>())
                .stdout(Stdio::null())
                .output()
                .unwrap();
            if !output.status.success() {
                return Err(anyhow!(
                    r#"
              {command}
              ^__ failed to execute
              "#
                ));
            }
        }
    }

    Ok(())
}
