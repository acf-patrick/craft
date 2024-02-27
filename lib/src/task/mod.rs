use self::enums::{Arch, Os};
use crate::job::Job;
use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use serde_yaml::Value;

mod enums;

pub struct Task {
    items: Vec<TaskItem>,
}

struct TaskItem {
    os: Os,
    arch: Arch,
    job: Job,
}

impl Task {
    pub fn new(yaml: Value) -> Result<Self> {
        match yaml {
            Value::Mapping(map) => {
                let mut task_items: Vec<TaskItem> = vec![];

                for (key, value) in map {
                    let os: Os = serde_yaml::from_value(key)?;

                    match value {
                        Value::String(_) => {
                            task_items.push(TaskItem {
                                os,
                                arch: Arch::Any,
                                job: Job::new(value)?,
                            });
                        }

                        Value::Mapping(map) => {
                            for (key, value) in map {
                                let arch: Arch = serde_yaml::from_value(key)?;

                                task_items.push(TaskItem {
                                    os: os.clone(),
                                    arch,
                                    job: Job::new(value)?,
                                });
                            }
                        }

                        _ => {
                            return Task::error("Unable to parse task");
                        }
                    }
                }

                Ok(Task { items: task_items })
            }

            Value::String(_) => Ok(Task {
                items: vec![TaskItem {
                    os: Os::Any,
                    arch: Arch::Any,
                    job: Job::new(yaml)?,
                }],
            }),

            _ => Task::error("`setup`, `build`, `run` tasks must be a mapping or string"),
        }
    }

    fn error(message: &str) -> Result<Self> {
        Err(anyhow!(
            r#"{}
{}
{}: {}
  {} running on windows
  {}
{}
{}:
  {}: {}
    {} running on linux
    {}
        "#,
            message.red(),
            "Example : ".underline().bold(),
            "windows".bright_blue(),
            "|".red(),
            "echo".green(),
            "./hello_world".green(),
            "or".cyan(),
            "linux".bright_blue(),
            "x86_64".bright_blue(),
            "|".red(),
            "echo".green(),
            "./hello_world".green()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
