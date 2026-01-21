# portfind

A CLI tool for bidirectional port and application name searching on Linux.

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/portfind)](https://crates.io/crates/portfind)

- 🇯🇵 [Japanese](README_jp.md)

## 📖 Description

**portfind** is a command-line tool that helps developers quickly identify which processes are using specific ports on Linux systems. It supports bidirectional searching:

- **Port → Process**: Find which application is using a specific port
- **Process → Port**: Find all ports used by a specific application
- **List All**: Display all active port connections

### Key Features

- 🔍 **Bidirectional Search**: Search by port number or application name
- 📋 **Process Manager Detection**: Identifies if processes are managed by systemd, Docker, Podman, or Cron
- ⚠️ **Safe Kill Warnings**: Prevents accidental termination of managed processes with helpful warnings
- 🎯 **Partial Match Search**: Supports partial name matching for flexible searches
- 📊 **Clean Table Output**: Formatted output with all essential information

## 🚀 Installation

### From source

```bash
git clone https://github.com/tanep3/portfind.git
cd portfind
cargo install --path .
```

### Build requirements

- Rust 1.70 or later
- Linux OS
- `ss` command (standard on most Linux distributions)

## 📚 Usage

### Basic Syntax

```bash
portfind [OPTIONS] [APP_NAME]
```

### Search by Port Number

Find the application using a specific port:

```bash
portfind --port 8080
# or shorthand
portfind -p 80
```

**Example Output:**
```
+-------+------+----------+---------------------------------+------+---------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER | MANAGER |
+-------+------+----------+---------------------------------+------+---------+
| 8080  | 12345| node     | /usr/bin/node server.js        | tane | -       |
+-------+------+----------+---------------------------------+------+---------+
```

### Search by Application Name

Find all ports used by an application (supports partial matching):

```bash
portfind node
portfind nginx
```

**Example Output:**
```
+-------+---------+----------+---------------------------------+------+---------+
| PORT  | PID     | PROCESS  | COMMAND                         | USER | MANAGER |
+-------+---------+----------+---------------------------------+------+---------+
| 8080  | 12345   | node     | /usr/bin/node server.js        | tane | -       |
| 3000  | 12346   | node     | /usr/bin/node next dev         | tane | -       |
| 5679  | 1581    | node     | node /usr/local/bin/n8n        | tane | docker  |
+-------+---------+----------+---------------------------------+------+---------+
```

### List All Ports

Display all active ports and their associated processes:

```bash
portfind --list
# or shorthand
portfind -l
```

**Example Output:**
```
+-------+------+----------+---------------------------------+----------+----------+
| PORT  | PID  | PROCESS  | COMMAND                         | USER     | MANAGER  |
+-------+------+----------+---------------------------------+----------+----------+
| 22    | 788  | sshd     | sshd: /usr/sbin/sshd -D         | root     | systemd  |
| 80    | 789  | nginx    | nginx: master process           | root     | systemd  |
| 443   | 790  | nginx    | nginx: worker process           | www-data | systemd  |
| 3000  | 12346 | node     | /usr/bin/node next dev         | tane     | -        |
| 8080  | 12345 | node     | /usr/bin/node server.js        | tane     | -        |
+-------+------+----------+---------------------------------+----------+----------+
```

### Kill a Process

Search and kill a process (with safety warnings):

```bash
portfind -p 8080 --kill
```

If the process is managed by systemd or another manager, you'll see a warning:

```
⚠️  Warning: Process 789 (nginx.service) is managed by systemd

  Directly killing this process will cause systemd to automatically restart it.

  Recommended commands:
    sudo systemctl stop nginx.service      # Stop service
    sudo systemctl disable nginx.service   # Disable auto-start
    sudo systemctl status nginx.service    # Check status

  Are you sure you want to kill it directly? (y/N):
```

## 📋 Options

| Option | Short | Description |
|--------|-------|-------------|
| `--help` | `-h` | Show help message |
| `--list` | `-l` | List all active ports |
| `--port <PORT>` | `-p` | Search by port number |
| `--kill` | `-k` | Kill the found process |
| `<APP_NAME>` | - | Search by application name (partial match) |

## 🏗️ Architecture

### Process Managers

**portfind** can detect and warn about processes managed by:

- **systemd**: System and user services
- **Docker**: Containerized applications
- **Podman**: Podman containers
- **Cron**: Scheduled tasks

### Technical Implementation

- **Port Information**: Uses the `ss` command to retrieve socket information
- **Process Details**: Reads directly from `/proc/[pid]/*` for maximum reliability
- **Manager Detection**: Analyzes `/proc/[pid]/cgroup` to identify process managers
- **User Information**: Parses `/etc/passwd` for user details

### Why This Approach?

Instead of relying solely on command output parsing, **portfind** combines:
- `ss` command for socket information (stable and reliable)
- Direct `/proc` filesystem access for process details (OS-agnostic and reliable)

This provides a balance between reliability and maintainability.

## 🔧 Development

### Building

```bash
cargo build --release
```

The binary will be available at `./target/release/portfind`.

### Running Tests

```bash
cargo test
```

### Code Quality

The project uses:
- **clap** 4.x for CLI argument parsing
- **tabled** 0.15.x for formatted table output
- **thiserror** 1.x for structured error handling
- **nix** 0.28.x for signal handling

## 📊 Output Fields

| Field | Description |
|-------|-------------|
| **PORT** | Port number in use |
| **PID** | Process ID |
| **PROCESS** | Process name |
| **COMMAND** | Full command line |
| **USER** | User running the process |
| **MANAGER** | Process manager (systemd/docker/podman/cron/-) |

## 🐛 Troubleshooting

### No ports found

If you see "No ports in use" or "Port not found":

1. Check if you're running as root: `sudo portfind -l`
2. Verify the process is actually listening: `ss -tulpn`
3. Ensure the port is in range (1-65535)

### Permission denied

Some process information requires elevated privileges:

```bash
sudo portfind -l
```

### Command not found

Make sure the `ss` command is installed:

```bash
# Ubuntu/Debian
sudo apt install iproute2

# RHEL/CentOS
sudo yum install iproute
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

Built with love for the Linux developer community.
