use std::collections::HashMap;
use serde_yaml::Value;
use serde::{Deserialize, Serialize};

pub struct Job {
    steps: HashMap<Option<Os>, HashMap<Option<Arch>, Vec<String>>>,
}

impl Job {
    pub fn new(yaml: Value) -> anyhow::Result<Self> {
        match yaml {
            Value::Mapping(map) => {
                for (key, value) in map {
                    match value {
                        Value::Mapping(map) => for (key, value) in map {},

                        _ => todo!(),
                    }
                }
            }

            _ => todo!(),
        }

        todo!()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    X86,
    X86_64,
    Arm,
    Aarch64,
    Loongarch64,
    M68k,
    Csky,
    Mips,
    Mips64,
    Powerpc,
    Powerpc64,
    Riscv64,
    S390x,
    Sparc64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Linux,
    Macos,
    Ios,
    Freebsd,
    Dragonfly,
    Netbsd,
    Openbsd,
    Solaris,
    Android,
    Windows,
}
