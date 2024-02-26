use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use serde_yaml::Value;

mod register;
pub use register::JobRegister;

#[derive(Default, Clone)]
pub struct Job {
    steps: Vec<Step>,
}

#[derive(Clone)]
enum Step {
    Instruction(Instruction),
    Concurrent(Box<Job>),
}

#[derive(Clone)]
enum Instruction {
    Job(String),
    Command(String),
}

impl Step {
    fn new_commands(commands: &str) -> Vec<Self> {
        commands
            .split("\n")
            .filter(|cmd| !cmd.is_empty())
            .map(|cmd| Step::Instruction(Instruction::Command(cmd.to_owned())))
            .collect()
    }

    fn new_job(job_name: &str) -> Self {
        Step::Instruction(Instruction::Job(job_name.to_owned()))
    }
}

impl Job {
    pub fn new(yaml: Value) -> Result<Self> {
        let mut job = Job { steps: vec![] };

        match yaml {
            Value::String(commands) => {
                job.steps = Step::new_commands(&commands);
            }

            Value::Sequence(steps) => {
                for yaml in steps {
                    match yaml {
                        Value::String(commands) => {
                            job.steps.extend(Step::new_commands(&commands));
                        }

                        Value::Mapping(map) => {
                            if let Some(job_name) = map.get("job") {
                                job.steps.push(Step::new_job(job_name.as_str().unwrap()));
                            } else if let Some(steps) = map.get("concurrent") {
                                let nested_job = Job::new(steps.clone())?;
                                job.steps.push(Step::Concurrent(Box::new(nested_job)));
                            } else {
                                let keys: Vec<String> = map
                                    .keys()
                                    .map(|key| key.as_str().unwrap().to_owned())
                                    .collect();

                                return Err(anyhow!(
                                    "{:?} {}",
                                    keys.bold(),
                                    " invalid keys found in `job` definition".red()
                                ));
                            }
                        }

                        _ => {
                            return Job::error("Job step must be a `string` or a `mapping`");
                        }
                    }
                }
            }

            _ => {
                return Job::error("Job must be a `string` or a `sequence`");
            }
        }

        Ok(job)
    }

    fn error(message: &str) -> Result<Self> {
        Err(anyhow!(
            r#"{}
{}:
- {} hello world
- {}: job_name
- {}:
- {}: job_1
- {}: job_2"#,
            message.red(),
            "hello_world".blue(),
            "echo".green(),
            "job".blue(),
            "concurrent".blue(),
            "job".blue(),
            "job".blue(),
        ))
    }
}
