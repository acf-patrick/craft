use crate::output::{JobSpinner, Spinner};

use super::{Job, JobRegister};
use anyhow::{anyhow, Result};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;
use std::{
    collections::HashMap,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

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
    pub indexing: Option<StepIndexing>,
}

pub struct StepIndexing {
    pub step_index: usize,
    pub step_count: Option<usize>,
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

    pub fn run(
        &mut self,
        cx: StepContext,
        spinner_group: Option<Arc<Mutex<MultiProgress>>>,
        envs: Option<HashMap<String, String>>,
    ) -> Result<()> {
        let (step_index, step_count) = if let Some(indexing) = &cx.indexing {
            (Some(indexing.step_index), indexing.step_count)
        } else {
            (None, None)
        };

        match self {
            Step::Instruction(instruction) => match instruction {
                Instruction::Command(command) => {
                    let parts: Vec<_> = command.split_whitespace().collect();

                    let spinner = if let Some(group) = &spinner_group {
                        let mut spinner =
                            Spinner::new(command, cx.job_depth, step_index, step_count);

                        let group = group.lock().unwrap();
                        spinner.register_to(&group);

                        Some(spinner)
                    } else {
                        None
                    };

                    let command = parts[0];
                    let args = &parts[1..];

                    let res = Command::new(command)
                        .args(args)
                        .envs(envs.unwrap_or(HashMap::new()))
                        .output()?;

                    if !res.status.success() {
                        let error_msg = String::from_utf8(res.stderr)
                            .unwrap_or("Unable to run command line".to_owned());

                        if let Some(spinner) = &spinner {
                            spinner.finish_as_failure();
                        }
                        return Err(anyhow!("{}", error_msg.red().on_bright_black()));
                    }

                    // end progression
                    if let Some(spinner) = spinner {
                        spinner.finish_as_success();
                    }
                }

                Instruction::Job(job_name) => {
                    if let Some(mut job) = cx.register.get(job_name) {
                        job.set_depth(cx.job_depth + 1);

                        if let Some(spinner_group) = spinner_group.clone() {
                            job.set_spinner_group(spinner_group);
                        } else {
                            job.disable_spinner();
                        }

                        let spinner = if let Some(group) = &spinner_group {
                            let mut spinner =
                                JobSpinner::new(job_name, cx.job_depth, step_index, step_count);

                            let group = group.lock().unwrap();
                            spinner.register_to(&group);

                            Some(spinner)
                        } else {
                            None
                        };

                        if let Err(err) = job.run(cx.register, envs.clone()) {
                            if let Some(spinner) = spinner {
                                spinner.finish_as_failure();
                            }

                            return Err(err);
                        }

                        if let Some(spinner) = spinner {
                            spinner.finish_as_success();
                        }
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
                let index = if let Some(indexing) = cx.indexing {
                    if indexing.step_count == Some(1) {
                        None
                    } else {
                        Some(format!(
                            "[{}/{}]",
                            indexing.step_index + 1,
                            if let Some(step_count) = indexing.step_count {
                                step_count.to_string()
                            } else {
                                "?".to_owned()
                            }
                        ))
                    }
                } else {
                    None
                };
                let bullet = format!("{}", "•".bold().bright_blue());
                let tabs = (0..cx.job_depth).map(|_| "  ").collect::<String>();

                if true {
                    println!(
                        "{}{} {}",
                        tabs,
                        if let Some(index) = index {
                            format!("{}", index.bold().dimmed())
                        } else {
                            bullet
                        },
                        "concurrent steps".bright_yellow(),
                    );
                }

                if let Some(spinner_group) = spinner_group {
                    job.set_spinner_group(spinner_group);
                }

                job.run_concurrently(cx.register, envs)?;
            }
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
            .map(|cmd| cmd.trim().split("&&"))
            .flatten()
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

        let mut step = Step::Instruction(Instruction::Job("custom_job".to_owned()));
        assert!(step
            .run(
                StepContext {
                    register: &register,
                    indexing: None,
                    job_depth: 0,
                },
                None,
                None
            )
            .is_ok());
    }

    #[test]
    fn step_run_should_fail() {
        let yaml: Value = serde_yaml::from_str("custom_job: echo custom job").unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let mut step = Step::Instruction(Instruction::Job("my_job".to_owned()));
        assert!(step
            .run(
                StepContext {
                    register: &register,
                    indexing: None,
                    job_depth: 0,
                },
                None,
                None
            )
            .is_err());
    }
}
