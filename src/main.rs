mod corporate;
mod excuse;
mod install;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bullshit")]
#[command(about = "A professional-grade bullshit generator for developers")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a corporate bullshit sentence
    Corporate,
    /// Generate a dev excuse for your daily standup
    Excuse,
    /// Install absolutely nothing, professionally
    Install {
        /// Number of fake packages to install
        #[arg(short, long, default_value_t = 30)]
        count: usize,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Corporate => corporate::generate(),
        Commands::Excuse => excuse::generate(),
        Commands::Install { count } => install::run(count),
    }
}
