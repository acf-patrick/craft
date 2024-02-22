use clap::{command, Args, Parser, Subcommand};

use dotenvy::dotenv;

mod setup;

#[derive(Parser)]
#[command(about = r#"
    ___  ____  _  _
   / __)(  _ \( \/ )
  ( (__  ) __// \/ \
   \___)(__)  \_)(_/

Yet another C/C++ package manager 📦🏗️
  "#)]
#[command(author = "acf-patrick")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize with new cmp.yml interactively
    Init(InitArgs),

    /// Create and initialize new repo
    New(InitArgs),
}

#[derive(Args)]
struct InitArgs {
    /// Template cpm.yml to use
    #[arg(short, long)]
    template: Option<String>,

    #[arg(short, long)]
    yes_all: bool
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv()?;

//    let cli = Cli::parse();

    Ok(())
}
