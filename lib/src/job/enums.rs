use crate::output::Spinner;

use super::{Job, JobRegister};
use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use std::{collections::HashMap, process::Command};

#[derive(Clone)]
pub enum Step {
    Instruction(Instruction),
    Concurrent(Box<Job>),
}

#[derive(Clone)]
pub enum Instruction {
    Job(String),
    Command(String),
}

pub struct StepContext<'a> {
    pub register: &'a JobRegister,
    pub job_depth: u16,
    pub spinner: Option<Spinner>,
}

#[allow(dead_code)]
impl Step {
    pub fn is_instruction(&self) -> bool {
        if let Step::Instruction(_) = self {
            true
        } else {
            false
        }
    }

    pub fn is_concurrent(&self) -> bool {
        if let Step::Concurrent(_) = self {
            true
        } else {
            false
        }
    }

    pub fn run(&self, mut cx: StepContext, envs: Option<HashMap<String, String>>) -> Result<()> {
        match self {
            Step::Instruction(instruction) => match instruction {
                Instruction::Command(command) => {
                    let parts: Vec<_> = command.split_whitespace().collect();

                    if let Some(spinner) = &mut cx.spinner {
                        let cmd_line = command.as_str();
                        spinner.set_command_line(cmd_line);
                    }

                    let command = parts[0];
                    let args = &parts[1..];

                    let res = Command::new(command)
                        .args(args)
                        .envs(envs.unwrap_or(HashMap::new()))
                        .output()?;

                    if !res.status.success() {
                        let error_msg = String::from_utf8(res.stderr)
                            .unwrap_or("Unable to run command line".to_owned());
                        return Err(anyhow!("{}", error_msg.red().on_bright_black()));
                    }
                }

                Instruction::Job(job_name) => {
                    if let Some(mut job) = cx.register.get(job_name) {
                        if cx.spinner.is_none() {
                            job.disable_spinner();
                        }

                        job.set_depth(cx.job_depth + 1);
                        job.run(cx.register, envs.clone())?;
                    } else {
                        return Err(anyhow!(
                            "Job `{}` {}",
                            job_name.on_red(),
                            "does not exist".red()
                        ));
                    }
                }
            },

            Step::Concurrent(job) => {
                job.run_concurrently(cx.register, envs)?;
            }
        }

        // end progression
        if let Some(spinner) = cx.spinner {
            spinner.finish();
        }

        Ok(())
    }
}

#[allow(dead_code)]
impl Instruction {
    pub fn is_job(&self) -> bool {
        if let Instruction::Job(_) = self {
            true
        } else {
            false
        }
    }

    pub fn is_command(&self) -> bool {
        if let Instruction::Command(_) = self {
            true
        } else {
            false
        }
    }
}

impl Step {
    pub fn new_commands(commands: &str) -> Vec<Self> {
        commands
            .split("\n")
            .filter(|cmd| !cmd.is_empty())
            .map(|cmd| Step::Instruction(Instruction::Command(cmd.to_owned())))
            .collect()
    }

    pub fn new_job(job_name: &str) -> Self {
        Step::Instruction(Instruction::Job(job_name.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use serde_yaml::Value;

    use super::*;

    #[test]
    fn run_step() {
        let yaml: Value = serde_yaml::from_str("custom_job: echo custom job").unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let step = Step::Instruction(Instruction::Job("custom_job".to_owned()));
        assert!(step
            .run(
                StepContext {
                    register: &register,
                    spinner: None,
                    job_depth: 0,
                },
                None
            )
            .is_ok());
    }

    #[test]
    fn step_run_should_fail() {
        let yaml: Value = serde_yaml::from_str("custom_job: echo custom job").unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let step = Step::Instruction(Instruction::Job("my_job".to_owned()));
        assert!(step
            .run(
                StepContext {
                    register: &register,
                    spinner: None,
                    job_depth: 0,
                },
                None
            )
            .is_err());
    }
}
