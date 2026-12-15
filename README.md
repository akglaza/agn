# agn

A lightweight command-line notification client written in Rust for sending messages to an `ntfy` server via HTTP POST.

## Features

- **Interactive Initialization:** Guided setup via `--init` to generate `~/.agn.toml`.
- **Flexible Input:** Accepts messages via the `-m` / `--message` flag or piped directly from `STDIN`.
- **Terminal-Safe STDIN Detection:** Automatically detects interactive terminals so the binary never hangs waiting for input if invoked without arguments.
- **Clean URL Normalization:** Handles trailing and leading slashes on server URLs and topics automatically.

## Prerequisites

- [Rust toolchain](https://rustup.rs/) (Edition 2024 or newer)
- OpenSSL development headers (if building on Linux with `reqwest`'s default TLS backend):
  - **Debian / Ubuntu:** `sudo apt install pkg-config libssl-dev`
  - **macOS:** No extra packages required (uses native Security framework)

## Installation

Clone the repository and build the release binary:

```bash
git clone <your-repo-url>
cd agn
cargo build --release
```

Copy the compiled binary into a directory on your `$PATH`:

```bash
# macOS / Linux (system-wide)
sudo cp target/release/agn /usr/local/bin/

## Configuration

Before sending notifications, initialize your configuration file:

```bash
agn --init
```

You will be prompted for your server URL and default topic:

```text
Enter URL (e.g., [https://ntfy.aaronglaza.com](https://ntfy.aaronglaza.com)): [https://ntfy.aaronglaza.com](https://ntfy.aaronglaza.com)
Enter Topic (e.g., test): test
Configuration saved to /Users/you/.agn.toml
```

This creates `~/.agn.toml` with the following structure:

```toml
URL = "[https://ntfy.aaronglaza.com](https://ntfy.aaronglaza.com)"
Topic = "test"
```

You can re-run `agn --init` at any time to overwrite the existing configuration, or edit `~/.agn.toml` directly.

## Usage

### Send a message using `-m` or `--message`

```bash
agn -m "Backup completed successfully"
agn --message "Deployment finished"
```

### Pipe a message from `STDIN`

```bash
echo "Server rebooted" | agn
```

Multi-line command output works as well:

```bash
df -h / | agn
```

> **Note:** If both `-m` and `STDIN` are provided, `-m` / `--message` takes precedence. Trailing newline characters from `STDIN` are trimmed automatically before sending.

## CLI Reference

| Flag | Description |
| :--- | :--- |
| `--init` | Prompt for `URL` and `Topic` and write them to `~/.agn.toml`. |
| `-m`, `--message <MESSAGE>` | Message body to send in the POST request. |
| `-h`, `--help` | Print help information. |

## Exit Codes

| Code | Meaning |
| :--- | :--- |
| `0` | Configuration saved or notification delivered (`2xx` HTTP response). |
| `1` | Missing configuration, invalid/empty input, network failure, or non-`2xx` HTTP status. |