use self::enums::{Arch, Os};
use crate::job::{Job, JobRegister};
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
                        Value::String(_) | Value::Sequence(_) => {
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

    pub fn run(&self, register: &JobRegister) -> Result<()> {
      
      
      todo!()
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

    #[test]
    fn parse_string() {
        let yaml = Value::String("echo setup 0\necho setup 1".to_owned());
        let task = Task::new(yaml).unwrap();

        assert_eq!(task.items.len(), 1);

        let item = &task.items[0];
        assert_eq!(item.arch, Arch::Any);
        assert_eq!(item.os, Os::Any);

        let steps = item.job.steps();
        assert_eq!(steps.len(), 2);

        for step in steps {
            assert!(step.is_instruction());
        }
    }

    #[test]
    fn parse_for_any_arch() {
        let yaml: Value = serde_yaml::from_str(
            r#"
windows: 
  - echo running on windows
  - job: custom_job
      "#,
        )
        .unwrap();

        let task = Task::new(yaml).unwrap();
        assert_eq!(task.items.len(), 1);

        let item = &task.items[0];
        assert_eq!(item.os, Os::Windows);
        assert_eq!(item.arch, Arch::Any);

        let steps = item.job.steps();
        assert_eq!(steps.len(), 2);
    }

    #[test]
    fn parse_multiple_arch() {
        let yaml: Value = serde_yaml::from_str(
            r#"
windows:
  x86:
    - job: main
  x86_64: |
    echo running on windows
    ./hello_world
linux: |
  echo running on linux
  ./hello_world
      "#,
        )
        .unwrap();

        let task = Task::new(yaml).unwrap();
        assert_eq!(task.items.len(), 3);

        let item = &task.items[0];
        assert_eq!(item.arch, Arch::X86);

        let steps = item.job.steps();
        assert_eq!(steps.len(), 1);

        let item = &task.items[1];
        assert_eq!(item.arch, Arch::X86_64);

        let steps = item.job.steps();
        assert_eq!(steps.len(), 2);

        assert_eq!(task.items[2].os, Os::Linux);
    }
}
