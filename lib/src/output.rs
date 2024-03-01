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
    pub fn new(tabulation: u16, step_index: Option<usize>, step_count: Option<usize>) -> Self {
        let tabs = [0..tabulation].map(|_| "  ").join("");

        let style = ProgressStyle::with_template(&format!(
            "{tabs}[{{prefix:.bold.dim}}] {{spinner}} {{wide_msg}}",
        ))
        .unwrap();

        let progress_bar = ProgressBar::new_spinner().with_style(style);

        if let Some(step_index) = step_index {
            progress_bar.set_prefix(format!(
                "{}/{}",
                step_index + 1,
                if let Some(step_count) = step_count {
                    format!("{}", step_count)
                } else {
                    "?".to_owned()
                }
            ));
        }

        progress_bar.enable_steady_tick(Duration::from_millis(50));

        Spinner {
            progress_bar,
            command: String::new(),
            slug: String::new(),
        }
    }

    pub fn set_command_line(&mut self, cmd_line: &str) {
        let parts: Vec<_> = cmd_line.split_whitespace().collect();
        let command = parts[0];
        let remainder = parts[1..].join(" ");

        self.command = command.to_owned();
        self.slug = remainder.clone();

        self.progress_bar
            .set_message(format!("{} {}", self.command.bright_magenta(), self.slug));
    }

    pub fn finish(&self) {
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
