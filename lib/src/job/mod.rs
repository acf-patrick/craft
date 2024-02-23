use anyhow::anyhow;
use owo_colors::OwoColorize;
use serde::Deserialize;
use serde_yaml::Value;

use self::enums::{Arch, Os};

mod enums;

pub struct Job {
    items: Vec<JobItem>,
}

#[derive(Deserialize, Default)]
struct JobItem {
    #[serde(default)]
    os: Os,

    #[serde(default)]
    arch: Arch,

    steps: String,
}

impl Job {
    pub fn new(yaml: Value) -> anyhow::Result<Self> {
        let mut job = Job { items: vec![] };

        match yaml {
            Value::Sequence(list) => {
                for value in list {
                    if value.is_mapping() {
                        let job_item = serde_yaml::from_value(value)?;
                        job.items.push(job_item);
                    } else {
                        return Err(anyhow!("{}", "job item must be a `mapping`".red()));
                    }
                }
            }

            Value::String(commands) => {
                let mut job_item = JobItem::default();
                job_item.steps = commands;
                job.items.push(job_item);
            }

            _ => {
                return Err(anyhow!("{}", "job should be a `string` or `sequence`"));
            }
        }

        Ok(job)
    }

    pub fn run(&self) -> anyhow::Result<()> {
        

        todo!()
    }
}
