use anyhow::{anyhow, Result};
use owo_colors::OwoColorize;
use std::collections::HashMap;

use serde_yaml::Value;

use super::Job;

pub struct JobRegister {
    jobs: HashMap<String, Job>,
}

impl JobRegister {
    pub fn new(yaml: Value) -> Result<Self> {
        if !yaml.is_mapping() {
            return Err(anyhow!(
                "{} {}",
                "jobs".bold(),
                " must be a `mapping`".red()
            ));
        }

        let map = yaml.as_mapping().unwrap();
        for (key, value) in map {
            let job_name = key.as_str().unwrap();
            
        }

        todo!()
    }

    pub fn get(&self, job_name: &str) -> Option<Job> {
        self.jobs.get(job_name).map(|job| job.clone())
    }
}
