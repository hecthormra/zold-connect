use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::{
    process::{Command as ProcessCommand, ExitCode},
    thread,
    time::Duration,
};

const DEVICE_CODE_URL: &str = "https://github.com/login/device/code";
const ACCESS_TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const USER_URL: &str = "https://api.github.com/user";

#[derive(Debug, Parser)]
#[command(name = "zold", version, about = "Direct SSH remote-shell access")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Open a direct SSH session (no ZOLD relay).
    Connect {
        /// SSH destination, such as user@192.168.1.20 or a ~/.ssh/config alias.
        destination: String,
        /// SSH server port.
        #[arg(short = 'p', long, default_value_t = 22)]
        port: u16,
        /// Optional private-key file path. The key stays on this device.
        #[arg(short = 'i', long)]
        identity: Option<String>,
    },
    /// Show local client and direct-SSH status.
    Status,
    /// Authenticate with GitHub using browser-based Device Flow.
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
}

#[derive(Debug, Subcommand)]
enum AuthCommand {
    /// Start GitHub browser authorization.
    Login,
}

#[derive(Debug, Deserialize)]
struct DeviceCode {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubUser {
    login: String,
}

fn validate_destination(destination: &str) -> Result<()> {
    if destination.is_empty()
        || destination.starts_with('-')
        || destination.chars().any(|c| c.is_whitespace() || c.is_control())
        || destination.starts_with('@')
        || destination.ends_with('@')
        || destination.matches('@').count() > 1
    {
        bail!("Invalid SSH destination. Use user@host or a host alias from ~/.ssh/config.");
    }
    Ok(())
}

fn direct_ssh(destination: &str, port: u16, identity: Option<&str>) -> Result<ExitCode> {
    validate_destination(destination)?;
    if port == 0 {
        bail!("SSH port must be between 1 and 65535");
    }
    if let Some(path) = identity {
        if path.trim().is_empty() {
            bail!("Identity-file path cannot be empty");
        }
    }

    let mut ssh = ProcessCommand::new("ssh");
    ssh.arg("-tt").arg("-p").arg(port.to_string());
    if let Some(path) = identity {
        ssh.arg("-i").arg(path);
    }
    // Keep OpenSSH's normal host-key verification and authentication behavior.
    // Never disable StrictHostKeyChecking or forward the local agent by default.
    ssh.arg(destination);

    let status = ssh
        .status()
        .context("Could not start 'ssh'. Install the OpenSSH client and ensure ssh is in PATH.")?;

    match status.code() {
        Some(code) => Ok(ExitCode::from(code.clamp(0, 255) as u8)),
        None => Ok(ExitCode::FAILURE),
    }
}

fn github_login() -> Result<()> {
    let client_id = std::env::var("ZOLD_GITHUB_CLIENT_ID")
        .context("Set ZOLD_GITHUB_CLIENT_ID to the Client ID of your GitHub OAuth App")?;
    if client_id.trim().is_empty() {
        bail!("ZOLD_GITHUB_CLIENT_ID is empty");
    }

    let http = reqwest::blocking::Client::builder()
        .user_agent(concat!("zold-connect/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(20))
        .build()?;

    let device: DeviceCode = http
        .post(DEVICE_CODE_URL)
        .header("Accept", "application/json")
        .form(&[("client_id", client_id.as_str()), ("scope", "read:user")])
        .send()
        .context("Could not contact GitHub Device Flow")?
        .error_for_status()
        .context("GitHub rejected the device authorization request")?
        .json()
        .context("GitHub returned an invalid device authorization response")?;

    println!("Authorize ZOLD Connect in your browser:");
    println!("  URL: {}", device.verification_uri);
    println!("  Code: {}", device.user_code);
    println!("Waiting for authorization... (Ctrl+C to cancel)");

    let mut interval = device.interval.unwrap_or(5).max(5);
    let deadline = std::time::Instant::now() + Duration::from_secs(device.expires_in);

    while std::time::Instant::now() < deadline {
        thread::sleep(Duration::from_secs(interval));
        let response = http
            .post(ACCESS_TOKEN_URL)
            .header("Accept", "application/json")
            .form(&[
                ("client_id", client_id.as_str()),
                ("device_code", device.device_code.as_str()),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ])
            .send()
            .context("Could not poll GitHub authorization status")?
            .error_for_status()
            .context("GitHub token endpoint returned an HTTP error")?
            .json::<TokenResponse>()
            .context("GitHub returned an invalid token response")?;

        if let Some(token) = response.access_token {
            let user: GithubUser = http
                .get(USER_URL)
                .bearer_auth(&token)
                .send()
                .context("Could not verify the GitHub account")?
                .error_for_status()
                .context("GitHub account verification failed")?
                .json()
                .context("GitHub returned an invalid account response")?;
            drop(token);
            println!("GitHub account verified: @{}", user.login);
            println!("The access token was kept in memory only and was not saved.");
            println!("GitHub login does not configure SSH access.");
            return Ok(());
        }

        match response.error.as_deref() {
            Some("authorization_pending") => continue,
            Some("slow_down") => interval = interval.saturating_add(5),
            Some("expired_token") => {
                bail!("GitHub device code expired; run 'zold auth login' again")
            }
            Some("access_denied") => bail!("GitHub authorization was denied"),
            Some(other) => bail!(
                "GitHub authorization failed: {}",
                response.error_description.as_deref().unwrap_or(other)
            ),
            None => bail!("GitHub returned neither an access token nor an error"),
        }
    }

    bail!("GitHub device code expired; run 'zold auth login' again")
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let cli = Cli::parse();

    let result = match cli.command {
        Some(Command::Connect {
            destination,
            port,
            identity,
        }) => direct_ssh(&destination, port, identity.as_deref()),
        Some(Command::Status) => {
            println!("ZOLD Connect CLI: installed");
            println!("Connection mode: direct OpenSSH");
            println!("Relay: not used");
            println!("SSH client: check with 'ssh -V'");
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Auth {
            command: AuthCommand::Login,
        }) => github_login().map(|()| ExitCode::SUCCESS),
        None => {
            println!("Run 'zold --help' to see available commands.");
            Ok(ExitCode::SUCCESS)
        }
    };

    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
