use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;
use std::process;

const NTFY_MAX_MESSAGE_BYTES: usize = 4096;

#[derive(Parser, Debug)]
#[command(name = "agn", about = "CLI notification sender for ntfy")]
struct Cli {
    /// Initialize the ~/.agn.toml configuration file
    #[arg(long)]
    init: bool,

    /// Message payload to send (falls back to STDIN if omitted)
    #[arg(short, long)]
    message: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct Config {
    #[serde(rename = "URL")]
    url: String,
    #[serde(rename = "Topic")]
    topic: String,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {}", err);
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let config_path = get_config_path()?;

    // 1. Handle --init flag
    if cli.init {
        return init_config(&config_path);
    }

    // 2. Check if config exists on normal runs
    if !config_path.exists() {
        return Err(format!(
            "Configuration file not found at {}. Please run the program with the --init flag first.",
            config_path.display()
        ));
    }

    // 3. Load and parse ~/.agn.toml
    let config = load_config(&config_path)?;

    // 4. Resolve message from -m/--message or STDIN
    let payload = resolve_message(cli.message)?;

    // 5. Send POST request to URL/Topic
    send_notification(&config, &payload)?;

    Ok(())
}

fn get_config_path() -> Result<PathBuf, String> {
    match dirs::home_dir() {
        Some(mut path) => {
            path.push(".agn.toml");
            Ok(path)
        }
        None => Err("Could not determine the user's home directory.".to_string()),
    }
}

fn init_config(path: &PathBuf) -> Result<(), String> {
    let url = prompt_input("Enter URL (e.g., https://ntfy.aaronglaza.com): ")?;
    let topic = prompt_input("Enter Topic (e.g., test): ")?;

    if url.is_empty() || topic.is_empty() {
        return Err("URL and Topic cannot be empty.".to_string());
    }

    let config = Config { url, topic };
    let toml_string = toml::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize configuration: {}", e))?;

    fs::write(path, toml_string)
        .map_err(|e| format!("Failed to write config to {}: {}", path.display(), e))?;

    println!("Configuration saved to {}", path.display());
    Ok(())
}

fn prompt_input(prompt: &str) -> Result<String, String> {
    print!("{}", prompt);
    io::stdout()
        .flush()
        .map_err(|e| format!("Failed to flush stdout: {}", e))?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read user input: {}", e))?;

    Ok(input.trim().to_string())
}

fn load_config(path: &PathBuf) -> Result<Config, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read config file {}: {}", path.display(), e))?;

    let config: Config = toml::from_str(&content)
        .map_err(|e| format!("Failed to parse {}: {}", path.display(), e))?;

    Ok(config)
}

fn resolve_message(flag_msg: Option<String>) -> Result<String, String> {
    // Prefer -m / --message if provided
    if let Some(msg) = flag_msg {
        return Ok(msg);
    }

    // Check if data is actually being piped into STDIN rather than waiting on an interactive terminal
    let mut stdin = io::stdin();
    if stdin.is_terminal() {
        return Err(
            "No message provided. Supply a message with -m/--message or pipe via STDIN."
                .to_string(),
        );
    }

    let mut buffer = String::new();
    stdin
        .read_to_string(&mut buffer)
        .map_err(|e| format!("Failed to read from STDIN: {}", e))?;

    let trimmed = buffer.trim_end_matches(&['\r', '\n'][..]).to_string();
    if trimmed.is_empty() {
        return Err("STDIN was empty; nothing to send.".to_string());
    }

    Ok(trimmed)
}

fn send_notification(config: &Config, message: &str) -> Result<(), String> {
    // ToDo: Come back around to this in the future and allow for .agn.toml to specify 4096 byte limit override, but for now just enforce the hard limit.
    // This is a hard limit imposed by ntfy for inline messages, and we should not exceed it; but, it can be overridden by the ntfy server operator if they choose to do so.
    if message.len() > NTFY_MAX_MESSAGE_BYTES {
        return Err(format!(
            "Message size ({} bytes) exceeds ntfy's maximum inline limit of {} bytes.",
            message.len(),
            NTFY_MAX_MESSAGE_BYTES
        ));
    }

    let base_url = config.url.trim_end_matches('/');
    let topic = config.topic.trim_start_matches('/');
    let endpoint = format!("{}/{}", base_url, topic);

    let client = reqwest::blocking::Client::new();
    let response = client
        .post(&endpoint)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(message.to_string())
        .send()
        .map_err(|e| format!("HTTP request to {} failed: {}", endpoint, e))?;

    let status = response.status();
    if !status.is_success() {
        let err_body = match response.text() {
            Ok(text) => text,
            Err(_) => String::from("<unreadable response body>"),
        };
        return Err(format!(
            "Server returned error status {}: {}",
            status, err_body
        ));
    }

    Ok(())
}