use super::Job;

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
