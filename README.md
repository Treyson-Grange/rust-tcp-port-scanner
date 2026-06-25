# TCP Port Scanner

An asynchronous TCP port scanner written in Rust using [Tokio](https://tokio.rs/). Concurrently probes ports across a configurable range, resolves hostnames before scanning, and reports results in a structured format.

Developed to learn Rust.

## Features

- Concurrent scanning via Tokio async tasks
- Explicit hostname/DNS resolution with clear error reporting
- Per-connection timeout handling
- Structured output with open port summary and scan statistics
- `--details` flag for full per-port results
- Clap-powered CLI with `--help`, argument validation, and sensible defaults

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024, stable toolchain)

## Build

```bash
cargo build --release
```

The compiled binary will be at `target/release/tcp_port_scanner`.

## Usage

```bash
tcp_port_scanner [HOST] [START_PORT] [END_PORT] [OPTIONS]
```

### Arguments

| Argument     | Description                   | Default     |
| ------------ | ----------------------------- | ----------- |
| `HOST`       | Target hostname or IP address | `127.0.0.1` |
| `START_PORT` | First port in the scan range  | `1`         |
| `END_PORT`   | Last port in the scan range   | `65535`     |

### Options

| Flag        | Description                                 |
| ----------- | ------------------------------------------- |
| `--details` | Print every port result, not just open ones |
| `--help`    | Print help                                  |

### Examples

Scan all ports on localhost:

```bash
cargo run -- localhost
```

Scan ports 1–1024 on a remote host:

```bash
cargo run -- scanme.nmap.org 1 1024
```

Scan with full per-port detail output:

```bash
cargo run -- localhost 20 100 --details
```

Run the release build directly:

```bash
./target/release/tcp_port_scanner localhost 1 1024
```

## Example Output

```
============================================
  TCP PORT SCANNER
  Target : localhost
  Range  : 1 - 1024
============================================
Resolved localhost -> 127.0.0.1
[*] Port 80 open
[*] Port 631 open

  --- Open Ports ---
  [OPEN]  Port 80
  [OPEN]  Port 631

============================================
  SCAN COMPLETE
  Scanned : 1024 ports
  Open    : 2
  Closed  : 1022
============================================
```

## Project Structure

```
src/
  args.rs      — CLI argument definitions (clap)
  scanner.rs   — Async scanning engine, hostname resolution, TCP connection logic
  utils.rs     — Output formatting and result reporting
  main.rs      — Entry point; parses args and invokes scanner
```

### TOO

- [ ] Allow output to file via CLI arg.
- [ ] Better readability by mapping well known ports to their service.
- [ ] Multiple hosts / CIDR range. Accept a list of hosts, or subnet, and scan them all.
