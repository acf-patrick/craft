use crate::spinner::Spinner;

use super::{Job, JobRegister};
use anyhow::{anyhow, Result};
use indicatif::MultiProgress;
use owo_colors::OwoColorize;
use std::{
    collections::HashMap,
    process::Command,
    sync::{Arc, Mutex},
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

#[derive(Clone)]
pub struct StepContext<'a> {
    pub register: &'a JobRegister,
    pub job_depth: u16,
    pub indexing: Option<StepIndexing>,
}

#[derive(Clone)]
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

    pub fn setup_spinner(
        &mut self,
        cx: StepContext,
        spinner_group: Arc<Mutex<MultiProgress>>,
    ) -> Spinner {
        let (step_index, step_count) = if let Some(indexing) = &cx.indexing {
            (Some(indexing.step_index), indexing.step_count)
        } else {
            (None, None)
        };

        match self {
            Step::Instruction(instruction) => match instruction {
                Instruction::Command(command) => {
                    let parts: Vec<_> = command.split_whitespace().collect();
                    let command = parts[0];
                    let args = &parts[1..];

                    let remainder = args.join(" ");
                    let mut spinner = Spinner::new(
                        &format!("{} {}", command.bright_magenta(), remainder),
                        cx.job_depth,
                        step_index,
                        step_count,
                    );

                    let spinner_group = spinner_group.lock().unwrap();
                    spinner.register_to(&spinner_group);

                    spinner
                }

                Instruction::Job(job_name) => {
                    let mut spinner = Spinner::new(
                        &format!("running {}", job_name.bright_yellow()),
                        cx.job_depth,
                        step_index,
                        step_count,
                    );

                    let group = spinner_group.lock().unwrap();
                    spinner.register_to(&group);

                    spinner
                }
            },

            Step::Concurrent(_) => {
                let mut spinner = Spinner::new(
                    &format!("{}", "concurrent steps".yellow()),
                    cx.job_depth,
                    step_index,
                    step_count,
                );

                let group = spinner_group.lock().unwrap();
                spinner.register_to(&group);

                spinner
            }
        }
    }

    pub fn run_with_spinner(
        &mut self,
        cx: StepContext,
        spinner: Option<Spinner>,
        spinner_group: Option<Arc<Mutex<MultiProgress>>>,
        envs: Option<HashMap<String, String>>,
    ) -> Result<()> {
        match self {
            Step::Instruction(instruction) => {
                match instruction {
                    Instruction::Command(command) => {
                        let parts: Vec<_> = command.split_whitespace().collect();
                        let command = parts[0];
                        let args = &parts[1..];

                        let res = Command::new(command)
                            .args(args)
                            .envs(envs.unwrap_or(HashMap::new()))
                            .output()?;

                        if !res.status.success() {
                            let error_msg = String::from_utf8(res.stderr)
                                .unwrap_or("Unable to run command line".to_owned());

                            if let Some(spinner) = spinner {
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

                            if let Err(err) = job.run(cx.register, envs.clone()) {
                                if let Some(spinner) = spinner {
                                    spinner.finish_as_failure();
                                }

                                return Err(err);
                            }

                            if let Some(spinner) = spinner {
                                spinner.finish_as_success();
                            }
                        }
                    }
                }
            }

            Step::Concurrent(job) => {
                if let Some(spinner_group) = spinner_group {
                    job.set_spinner_group(spinner_group);
                }

                job.run_concurrently(cx.register, envs)?;

                if let Some(spinner) = spinner {
                    spinner.finish_as_success();
                }
            }
        }

        Ok(())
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
                    let command = parts[0];
                    let args = &parts[1..];

                    let spinner = if let Some(group) = &spinner_group {
                        let remainder = args.join(" ");
                        let mut spinner = Spinner::new(
                            &format!("{} {}", command.bright_magenta(), remainder),
                            cx.job_depth,
                            step_index,
                            step_count,
                        );

                        let group = group.lock().unwrap();
                        spinner.register_to(&group);

                        Some(spinner)
                    } else {
                        None
                    };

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
                    // job_name should have been registered
                    if let Some(mut job) = cx.register.get(job_name) {
                        job.set_depth(cx.job_depth + 1);

                        if let Some(spinner_group) = spinner_group.clone() {
                            job.set_spinner_group(spinner_group);
                        } else {
                            job.disable_spinner();
                        }

                        let spinner = if let Some(group) = &spinner_group {
                            let mut spinner = Spinner::new(
                                &format!("running {}", job_name.bright_yellow()),
                                cx.job_depth,
                                step_index,
                                step_count,
                            );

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
                let spinner = if let Some(group) = &spinner_group {
                    let mut spinner = Spinner::new(
                        &format!("{}", "concurrent steps".yellow()),
                        cx.job_depth,
                        step_index,
                        step_count,
                    );

                    let group = group.lock().unwrap();
                    spinner.register_to(&group);

                    Some(spinner)
                } else {
                    None
                };

                if let Some(spinner_group) = spinner_group {
                    job.set_spinner_group(spinner_group);
                }

                job.run_concurrently(cx.register, envs)?;

                if let Some(spinner) = spinner {
                    spinner.finish_as_success();
                }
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
