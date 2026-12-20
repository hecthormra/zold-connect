use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "zold",
    version,
    about = "Secure temporary remote-shell access"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start an authenticated temporary remote session (not implemented yet).
    Connect,
    /// Show local client and configuration status.
    Status,
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Some(Command::Connect) => {
            eprintln!("ZOLD Connect is under development; remote sessions are not available yet.");
            eprintln!("No keys or credentials were created or transmitted.");
            std::process::exit(2);
        }
        Some(Command::Status) => {
            println!("ZOLD Connect CLI: installed");
            println!("Remote session: not configured");
            println!("Authentication: not configured");
            println!("Relay: not configured");
        }
        None => {
            println!("Run 'zold --help' to see available commands.");
        }
    }
}
