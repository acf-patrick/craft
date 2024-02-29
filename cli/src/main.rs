use clap::{command, Args, Parser, Subcommand};

use dotenvy::dotenv;

mod setup;

#[derive(Parser)]
#[command(about = r#"
 ________  ________  ________  ________ _________   
|\   ____\|\   __  \|\   __  \|\   ____\\___   ___\ 
\ \  \___|\ \  \|\  \ \  \|\  \ \  \__/\|___ \  \_| 
 \ \  \    \ \   _  _\ \   __  \ \   __\    \ \  \  
  \ \  \____\ \  \\  \\ \  \ \  \ \  \_|     \ \  \ 
   \ \_______\ \__\\ _\\ \__\ \__\ \__\       \ \__\
    \|_______|\|__|\|__|\|__|\|__|\|__|        \|__|

Compose tasks with seamless concurrency 🔨✨"#)]
#[command(author = "acf-patrick")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Specify config file to use
    #[arg(short, long)]
    config: Option<String>,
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

    /// Pull project components
    Pull,

    /// Execute a job
    Job { name: String },

    #[command(
        about = "Execute task",
        long_about = r#"Execute task.
Task items defined for 'any' architecture or OS will be ran before any other specific task items."#
    )]
    Task { name: String },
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
    let cli = Cli::parse();

    dotenv()?;

    match cli.command {
        Commands::Build => {}

        Commands::Init(args) => {}

        Commands::Job { name } => {}

        Commands::New(args) => {}

        Commands::Pull => {}

        Commands::Run => {}

        Commands::Setup => {}

        Commands::Task { name } => {}
    }

    Ok(())
}
