use std::time::Duration;

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;

pub struct Spinner {
    progress_bar: ProgressBar,
    command: String,
    slug: String,
}

/// Progress spinner for command lines
impl Spinner {
    pub fn new(
        cmd_line: &str,
        tabulation: u16,
        step_index: Option<usize>,
        step_count: Option<usize>,
    ) -> Self {
        let tabs = (0..tabulation).map(|_| "  ").collect::<String>();

        let parts: Vec<_> = cmd_line.split_whitespace().collect();
        let command = parts[0];
        let remainder = parts[1..].join(" ");

        let style = ProgressStyle::with_template(&format!(
            "{tabs}{{prefix:.bold.dim}}{{spinner}} {{wide_msg}}",
        ))
        .unwrap();

        let prefix = if let Some(step_index) = step_index {
            if step_count == Some(1) {
                ">".to_owned()
            } else {
                format!(
                    "[{}/{}]",
                    step_index + 1,
                    if let Some(step_count) = step_count {
                        step_count.to_string()
                    } else {
                        "?".to_owned()
                    }
                )
            }
        } else {
            ">".to_owned()
        };

        let progress_bar = ProgressBar::new_spinner()
            .with_style(style)
            .with_prefix(prefix)
            .with_message(format!("{} {}", command.bright_magenta(), remainder));

        progress_bar.enable_steady_tick(Duration::from_millis(50));

        Spinner {
            progress_bar,
            command: command.to_owned(),
            slug: remainder,
        }
    }

    pub fn finish_as_failure(&self) {
        self.progress_bar.finish_with_message(format!(
            "{} {} {}",
            "✗".red().bold(),
            self.command.bright_magenta(),
            self.slug
        ));
    }

    pub fn finish_as_success(&self) {
        self.progress_bar.finish_with_message(format!(
            "{} {} {}",
            "✔".green().bold(),
            self.command.bright_magenta(),
            self.slug
        ));
    }

    pub fn register_to(&mut self, group: &MultiProgress) {
        self.progress_bar = group.add(self.progress_bar.clone());
    }
}

pub struct JobSpinner {
    progress_bar: ProgressBar,
    job_name: String,
}

/// Progress spinner for command lines
impl JobSpinner {
    pub fn new(
        job_name: &str,
        tabulation: u16,
        step_index: Option<usize>,
        step_count: Option<usize>,
    ) -> Self {
        let tabs = (0..tabulation).map(|_| "  ").collect::<String>();

        let style = ProgressStyle::with_template(&format!(
            "{tabs}{{prefix:.bold.dim}}{{spinner}} {{wide_msg}}",
        ))
        .unwrap();

        let prefix = if let Some(step_index) = step_index {
            if step_count == Some(1) {
                ">".to_owned()
            } else {
                format!(
                    "[{}/{}]",
                    step_index + 1,
                    if let Some(step_count) = step_count {
                        step_count.to_string()
                    } else {
                        "?".to_owned()
                    }
                )
            }
        } else {
            ">".to_owned()
        };

        let progress_bar = ProgressBar::new_spinner()
            .with_style(style)
            .with_prefix(prefix)
            .with_message(format!("running {}", job_name.bright_yellow()));

        progress_bar.enable_steady_tick(Duration::from_millis(50));

        JobSpinner {
            progress_bar,
            job_name: job_name.to_owned(),
        }
    }

    pub fn finish_as_failure(&self) {
        self.progress_bar.finish_with_message(format!(
            "{} running {}",
            "✗".red().bold(),
            self.job_name.bright_yellow()
        ));
    }

    pub fn finish_as_success(&self) {
        self.progress_bar.finish_with_message(format!(
            "{} running {}",
            "✔".green().bold(),
            self.job_name.bright_yellow()
        ));
    }

    pub fn register_to(&mut self, group: &MultiProgress) {
        self.progress_bar = group.add(self.progress_bar.clone());
    }
}
