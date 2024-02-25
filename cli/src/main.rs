use clap::{command, Args, Parser, Subcommand};

use dotenvy::dotenv;

mod setup;

#[derive(Parser)]
#[command(about = r#"
 ________  ________  ________  ________ _________   
|\   ____\|\   __  \|\   __  \|\  _____\\___   ___\ 
\ \  \___|\ \  \|\  \ \  \|\  \ \  \__/\|___ \  \_| 
 \ \  \    \ \   _  _\ \   __  \ \   __\    \ \  \  
  \ \  \____\ \  \\  \\ \  \ \  \ \  \_|     \ \  \ 
   \ \_______\ \__\\ _\\ \__\ \__\ \__\       \ \__\
    \|_______|\|__|\|__|\|__|\|__|\|__|        \|__|

It's not a package manager 🏗️"#)]
#[command(author = "acf-patrick")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize with new craft.yml interactively
    Init(InitArgs),

    /// Create and initialize new repo
    New(InitArgs),

    /// Run build steps
    Build,

    /// Run setup steps. Setup steps are called automatically on component pull.
    Setup,

    /// Run the project
    Run,
}

#[derive(Args)]
struct InitArgs {
    /// Template cpm.yml to use
    #[arg(short, long)]
    template: Option<String>,

    #[arg(short, long)]
    yes_all: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv()?;

    let cli = Cli::parse();

    Ok(())
}
