use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use std::collections::HashMap;

use serde_yaml::Value;

use super::Job;

#[derive(Clone)]
pub struct JobRegister {
    jobs: HashMap<String, Job>,
}

impl JobRegister {
    pub fn new(yaml: Value) -> Result<Self> {
        if !yaml.is_mapping() {
            return JobRegister::error("`jobs` must be a `mapping`");
        }

        let mut jobs = HashMap::<String, Job>::new();

        let map = yaml.as_mapping().unwrap();
        for (key, value) in map {
            let job_name = key.as_str().unwrap();
            let job = Job::new(value.clone())?;

            jobs.insert(job_name.to_owned(), job);
        }

        Ok(JobRegister { jobs })
    }

    /// Check inner jobs existence
    pub fn check(&self) -> Result<()> {
        for (_, job) in &self.jobs {
            job.check(self)?;
        }

        Ok(())
    }

    pub fn get(&self, job_name: &str) -> Option<Job> {
        self.jobs.get(job_name).map(|job| job.clone())
    }

    fn error(message: &str) -> Result<Self> {
        Err(anyhow!(
            r#"{}
{}
{}:
  {}: {} job \#1
  {}: {} job \#2
  {}:
    - {}: job_1
    - {}: job_2
      "#,
            message.red(),
            "Example :".underline().bold(),
            "jobs".blue(),
            "job_1".blue(),
            "echo".green(),
            "job_2".blue(),
            "echo".green(),
            "job_1_2".blue(),
            "job".blue(),
            "job".blue(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use serde_yaml::Value;

    use super::JobRegister;

    #[test]
    fn parse() {
        let yaml: Value = serde_yaml::from_str(
            r#"
job_1: echo job \#1
job_2: echo job \#2
main:
  - echo hello world
  - job: job_1
  - job: job_2
  - concurrent:
    - echo 1
    - concurrent:
      - echo inner 1
      - echo inner 2
    - echo 2
    "#,
        )
        .unwrap();

        let register = JobRegister::new(yaml).unwrap();
        assert!(register.get("job_1").is_some());
        assert!(register.get("job_2").is_some());

        let job = register.get("main").unwrap();
        assert_eq!(job.steps.len(), 4);
    }

    #[test]
    fn check_should_pass() {
        let yaml: Value = serde_yaml::from_str(
            r#"
inner_job: echo job
custom_job:
  - echo
  - job: inner_job
      "#,
        )
        .unwrap();

        let job = JobRegister::new(yaml).unwrap();
        assert!(job.check().is_ok());
    }

    #[test]
    fn check_should_fail() {
        let yaml: Value = serde_yaml::from_str(
            r#"
inner_job: echo job
custom_job:
- echo
- job: job
    "#,
        )
        .unwrap();

        let job = JobRegister::new(yaml).unwrap();
        assert!(job.check().is_err());
    }
}
