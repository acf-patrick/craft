use serde::{Deserialize, Serialize};

use self::enums::{Arch, Os};

mod enums;

#[derive(Deserialize, Serialize)]
struct Job;

pub struct Task {
    items: Vec<TaskItem>,
}

#[derive(Deserialize, Default)]
struct TaskItem {
    #[serde(default)]
    os: Os,

    #[serde(default)]
    arch: Arch,

    jobs: Vec<Job>,
}
