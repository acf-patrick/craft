use std::{collections::HashMap, process::Command, thread};

use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use serde_yaml::Value;

use enums::Step;

mod enums;
mod register;
pub use register::JobRegister;

use crate::job::enums::Instruction;

#[derive(Default, Clone)]
pub struct Job {
    steps: Vec<Step>,
    depth: u16,
}

impl Job {
    pub fn new(yaml: Value) -> Result<Self> {
        let mut job = Job {
            steps: vec![],
            depth: 0,
        };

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
                                let mut nested_job = Job::new(steps.clone())?;
                                nested_job.set_depth(job.depth + 1);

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

    fn set_depth(&mut self, depth: u16) {
        self.depth = depth;

        for step in &mut self.steps {
            if let Step::Concurrent(job) = step {
                job.set_depth(depth + 1);
            }
        }
    }

    pub fn steps(&self) -> Vec<Step> {
        self.steps.clone()
    }

    pub fn check(&self, register: &JobRegister) -> Result<()> {
        for step in &self.steps {
            match step {
                Step::Instruction(instruction) => {
                    if let Instruction::Job(job_name) = instruction {
                        if register.get(job_name).is_none() {
                            return Err(anyhow!(
                                r#"{} Job `{}` {}"#,
                                "✗".red(),
                                job_name.bold().red(),
                                "does not exist".red()
                            ));
                        }
                    }
                }

                Step::Concurrent(job) => {
                    job.check(register)?;
                }
            }
        }

        Ok(())
    }

    fn run_step(
        step: &Step,
        register: &JobRegister,
        envs: Option<HashMap<String, String>>,
        depth: u16,
    ) -> Result<()> {
        match step {
            Step::Instruction(instruction) => match instruction {
                Instruction::Command(command) => {
                    let parts: Vec<_> = command.split_whitespace().collect();
                    let command = parts[0];
                    let args = &parts[1..];

                    let res = Command::new(command).args(args).output()?;
                    if !res.status.success() {
                        let error_msg = String::from_utf8(res.stderr)
                            .unwrap_or("Unable to run command line".to_owned());
                        return Err(anyhow!("{}", error_msg.red().on_bright_black()));
                    }
                }

                Instruction::Job(job_name) => {
                    let mut job = register.get(job_name).unwrap();
                    job.set_depth(depth + 1);
                    job.run(register, envs.clone())?;
                }
            },

            Step::Concurrent(job) => {
                job.run_concurrently(register, envs)?;
            }
        }

        Ok(())
    }

    fn run_concurrently(
        &self,
        register: &JobRegister,
        envs: Option<HashMap<String, String>>,
    ) -> Result<()> {
        let threads: Vec<_> = self
            .steps
            .iter()
            .map(|step| {
                let step = step.clone();
                let register = register.clone();
                let envs = envs.clone();
                let depth = self.depth;

                thread::spawn(move || -> Result<()> {
                    Job::run_step(&step, &register, envs, depth)?;
                    Ok(())
                })
            })
            .collect();

        for thread in threads {
            thread.join().unwrap()?;
        }

        Ok(())
    }

    pub fn run(&self, register: &JobRegister, envs: Option<HashMap<String, String>>) -> Result<()> {
        for step in &self.steps {
            Job::run_step(step, register, envs.clone(), self.depth)?;
        }

        Ok(())
    }

    fn error(message: &str) -> Result<Self> {
        Err(anyhow!(
            r#"{}
{}
{}:
  - {} hello world
  - {}: job_name
  - {}:
    - {}: job_1
    - {}: job_2"#,
            message.red(),
            "Example :".underline().bold(),
            "custom_job".bright_blue(),
            "echo".green(),
            "job".bright_blue(),
            "concurrent".bright_blue(),
            "job".bright_blue(),
            "job".bright_blue(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::{cmp::min, fmt::Write, time::Duration};

    use indicatif::{MultiProgress, ProgressBar, ProgressState, ProgressStyle};
    use tests::enums::Instruction;

    use super::*;

    //     #[test]
    fn test_spinner() {
        let style = ProgressStyle::with_template("{spinner:.green} {msg:.cyan.bold}").unwrap();

        let pb = ProgressBar::new(0);
        pb.set_style(style);
        pb.set_message("Progression : ");
        pb.enable_steady_tick(Duration::from_millis(500));

        thread::sleep(Duration::from_secs(3));
        pb.finish_with_message("Done.");
    }

    #[test]
    fn test_job_depths() {
        let yaml: Value = serde_yaml::from_str(
            r#"
- echo hello world
- concurrent:
  - echo 1
  - concurrent:
    - echo inner 1
    - echo inner 2
  - echo 2
      "#,
        )
        .unwrap();
        let job = Job::new(yaml).unwrap();

        assert_eq!(job.depth, 0);

        let step = &job.steps[1];
        if let Step::Concurrent(job) = step {
            assert_eq!(job.depth, 1);

            let step = &job.steps[1];
            if let Step::Concurrent(job) = step {
                assert_eq!(job.depth, 2);
            }
        }
    }

    #[test]
    fn test_run() {
        let yaml: Value = serde_yaml::from_str(
            r#"
job_1: echo job \#1
job_2: echo job \#2
      "#,
        )
        .unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let yaml: Value = serde_yaml::from_str(
            r#"
- echo first step
- job: job_1
- job: job_2
    "#,
        )
        .unwrap();
        let job = Job::new(yaml).unwrap();

        assert!(job.run(&register, None).is_ok());
    }

    #[test]
    fn test_run_concurrent_steps() {
        let yaml: Value = serde_yaml::from_str(
            r#"
job_1: echo job \#1
job_2: echo job \#2
      "#,
        )
        .unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let yaml: Value = serde_yaml::from_str(
            r#"
- echo first step
- concurrent:
  - echo concurrent steps
  - job: job_1
  - job: job_2
    "#,
        )
        .unwrap();
        let job = Job::new(yaml).unwrap();

        assert!(job.run(&register, None).is_ok());
    }

    #[test]
    fn parse_string() {
        let job = Job::new(Value::String("echo step 1\necho step 2".to_owned())).unwrap();
        assert!(job.steps[0].is_instruction());
        assert_eq!(job.steps.len(), 2);
    }

    #[test]
    fn parse_sequence() {
        let sequence: Value = serde_yaml::from_str(
            r#"
- echo step 1
- echo step 2
- job: job_name
          "#,
        )
        .unwrap();

        let job = Job::new(sequence).unwrap();
        assert_eq!(job.steps.len(), 3);

        let step = &job.steps[2];
        assert!(step.is_instruction());

        if let Step::Instruction(instruction) = step {
            assert!(instruction.is_job());
        }
    }

    #[test]
    fn parse_concurrent_steps() {
        let yaml: Value = serde_yaml::from_str(
            r#"
- echo begin concurrent tasks
- concurrent:
  - |
    echo command 1
    echo command 2
  - job: inner_job
      "#,
        )
        .unwrap();

        let job = Job::new(yaml).unwrap();
        assert_eq!(job.steps.len(), 2);

        let step = &job.steps[1];
        assert!(step.is_concurrent());

        if let Step::Concurrent(job) = step {
            assert_eq!(job.steps.len(), 3);

            for i in 0..2 {
                let step = &job.steps[i];
                assert!(step.is_instruction());

                if let Step::Instruction(instruction) = step {
                    assert!(instruction.is_command());
                }
            }

            let step = &job.steps[2];
            assert!(step.is_instruction());

            if let Step::Instruction(instruction) = step {
                assert!(instruction.is_job());

                if let Instruction::Job(job_name) = instruction {
                    assert_eq!(job_name, "inner_job");
                }
            }
        }
    }

    #[test]
    fn parse_nested_concurrent_steps() {
        let yaml: Value = serde_yaml::from_str(
            r#"
- echo hello world
- job: custom_job
- concurrent:
  - echo step 1
  - concurrent:
    - echo innert step 1
    - echo innert step 2
  - echo step 2
      "#,
        )
        .unwrap();

        let job = Job::new(yaml).unwrap();
        assert_eq!(job.steps.len(), 3);

        assert!(job.steps[0].is_instruction());
        if let Step::Instruction(instruction) = &job.steps[0] {
            assert!(instruction.is_command());
        }

        assert!(job.steps[1].is_instruction());
        if let Step::Instruction(instruction) = &job.steps[1] {
            assert!(instruction.is_job());

            if let Instruction::Job(job_name) = instruction {
                assert_eq!(job_name, "custom_job");
            }
        }

        assert!(job.steps[2].is_concurrent());
        if let Step::Concurrent(job) = &job.steps[2] {
            assert_eq!(job.steps.len(), 3);

            assert!(job.steps[0].is_instruction());
            if let Step::Instruction(instruction) = &job.steps[0] {
                assert!(instruction.is_command());
            }

            assert!(job.steps[2].is_instruction());
            if let Step::Instruction(instruction) = &job.steps[2] {
                assert!(instruction.is_command());
            }

            assert!(job.steps[1].is_concurrent());
            if let Step::Concurrent(job) = &job.steps[1] {
                assert_eq!(job.steps.len(), 2);

                for i in 0..2 {
                    let step = &job.steps[i];
                    assert!(step.is_instruction());

                    if let Step::Instruction(instruction) = step {
                        assert!(instruction.is_command());
                    }
                }
            }
        }
    }

    #[test]
    fn job_check_should_pass() {
        let yaml: Value = serde_yaml::from_str(
            r#"
custom_job:
  - echo 1
  - concurrent:
    - echo inner 1
    - echo inner 2
      "#,
        )
        .unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let yaml: Value = serde_yaml::from_str(
            r#"
- echo step 1
- job: custom_job
      "#,
        )
        .unwrap();
        let job = Job::new(yaml).unwrap();

        assert!(job.check(&register).is_ok());
    }

    #[test]
    fn job_check_should_fail() {
        let yaml: Value = serde_yaml::from_str(
            r#"
custom_job:
  - echo
      "#,
        )
        .unwrap();
        let register = JobRegister::new(yaml).unwrap();

        let yaml: Value = serde_yaml::from_str(r#"- job: job"#).unwrap();
        let job = Job::new(yaml).unwrap();

        assert!(job.check(&register).is_err());
    }
}
