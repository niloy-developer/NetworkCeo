# NetworkCeo (`nccli`)

![Rust](https://img.shields.io/badge/built_with-Rust-orange?logo=rust)
![Linux](https://img.shields.io/badge/platform-Linux-blue?logo=linux)
![License: MIT](https://img.shields.io/badge/license-MIT-green)

NetworkManager is great, but `nmcli` commands get long fast and are annoying to remember when you just want to switch DNS, check device speed, or toggle a profile. I built **NetworkCeo (`nccli`)** so I could use short commands, readable tables, and safe rollback timers instead of digging through man pages. It is written in Rust and talks directly to [NetworkManager](https://gitlab.freedesktop.org/NetworkManager/NetworkManager) over [D-Bus](https://wiki.freedesktop.org/Software/dbus/) (no shell wrappers around `nmcli`).

## Quick start

```bash
# See your active connections
nccli ls -a
# ● Home-5G    Wi-Fi     activated   wlan0   192.168.1.42/24

# Switch DNS using a preset
nccli dns set <UUID> cloudflare
# ✔ DNS updated for <UUID> -> 1.1.1.1, 1.0.0.1

# Watch live download/upload speed on an interface
nccli dev speed wlan0
# ↓ 4.20 MB/s   |   ↑ 310.50 KB/s

# Check internet connectivity
nccli check
# ✔ Connectivity: full
```

## Checkpoints (auto-rollback)

This is the main reason I use `nccli` before changing anything risky. You can snapshot a device with a countdown timer—if your change breaks your connection, NetworkManager automatically restores the old state when the timer hits zero.

![checkpoint demo](asset/checkpoint.gif)

Example: create a 30-second checkpoint, test a DNS change, and either keep it or revert it:

```bash
# 1. Start a 30-second safety timer on wlan0
nccli cp create wlan0 -t 30

# 2. Make a risky change (e.g. switch DNS or set a static IP)
nccli dns set <UUID> cloudflare

# 3a. If everything works, delete the checkpoint to keep your changes:
nccli cp del 1

# 3b. If something broke, either wait 30s for auto-rollback or revert right away:
nccli cp rollback 1
```

## Installation

Running the binary only requires Linux with a running `NetworkManager` daemon. Some commands (editing system-wide connections, global DNS, or checkpoints) may prompt via polkit or require `sudo`.

### GitLab Releases
Download the latest binary from [GitLab Releases](https://gitlab.com/niloydev/networkceo/-/releases) or [Github Releases](https://github.com/niloy-developer/NetworkCeo/releases), make it executable, and move it onto your `PATH`:

```bash
chmod +x nccli
sudo mv nccli /usr/local/bin/nccli
```

### Build from source
Building from source requires [Rust](https://www.rust-lang.org/) (`cargo`) installed:

```bash
git clone https://gitlab.com/niloydev/networkceo.git
#or
git clone https://github.com/niloy-developer/NetworkCeo.git 
cd nccli
cargo build --release
sudo install -Dm755 target/release/nccli /usr/local/bin/nccli
```

## Usage

```bash
nccli <command> [subcommand] [arguments] [flags]
```

> **Tip:** Wherever `<ID>` is shown, you can pass either the connection name (e.g. `"Home-5G"`) or its UUID.

![connection](asset/connection.png)

### Connections

| Command / Alias | Arguments & Flags | Description |
| :--- | :--- | :--- |
| `nccli list` / `ls` | `[-a, --active]` | Show all saved connections (`-a` shows only active ones) |
| `nccli show` | `<ID>` | Inspect saved settings and live IP/gateway info |
| `nccli on` / `up` | `<ID>` | Turn on (activate) a connection |
| `nccli off` / `down` | `<ID>` | Turn off (deactivate) an active connection |
| `nccli switch` / `sw` | `<ID> [-k, --keep <ID>]` | Activate one connection and turn off all others (`-k` is repeatable) |
| `nccli create` / `c` | `<NAME> [TYPE] [-i, --iface <IFACE>] [--ip <CIDR>] [--gw <GW>]` | Create a new profile (default type: `ethernet`) |
| `nccli clone` / `cc` | `<ID> <NEW_NAME>` | Duplicate an existing profile under a new name |
| `nccli modify` / `mod` | `<ID> [--name] [--autoconnect <BOOL>] [--priority <NUM>] [--iface <IFACE/none>] [--mtu <NUM>] [--dhcp] [--ip <CIDR>] [--gw <GW>]` | Edit an existing profile and hot-apply changes |
| `nccli delete` / `del` | `<ID>` | Permanently delete a saved connection profile |
| `nccli air` / `airplane` | — | Toggle global networking on/off (airplane mode) |
| `nccli reload` | `[-a, --all] [-c, --conf] [-d, --dns] [-p, --profiles]` | Reload NetworkManager config, DNS, or saved disk profiles |
| `nccli check` | — | Check current internet connectivity state |

*Connection commands handle viewing, toggling, creating, and editing saved NetworkManager profiles.*

---

![device](asset/device.png)

### Devices (`device` / `dev`)

| Command / Alias | Arguments & Flags | Description |
| :--- | :--- | :--- |
| `nccli dev list` / `ls` | `[-a, --all]` | List network interfaces (`-a` includes unrealized virtual devices) |
| `nccli dev show` | `<IFACE>` | Show driver, MAC, link speed, IP, and compatible profiles |
| `nccli dev set` | `<IFACE> [-a, --autoconnect <BOOL>] [-m, --managed <BOOL>]` | Toggle device autoconnect or NetworkManager management |
| `nccli dev connect` / `con` | `<IFACE>` | Auto-connect a device using its best saved profile |
| `nccli dev disconnect` / `dis` | `<IFACE>` | Disconnect an active device |
| `nccli dev delete` / `del` | `<IFACE>` | Delete a virtual/software interface |
| `nccli dev lldp` | `<IFACE>` | Show upstream switch and port info via LLDP |
| `nccli dev speed` | `<IFACE> [-m, --ms <INTERVAL>]` | Live RX/TX bandwidth speedometer (default: `1000`ms) |

*Device commands inspect and control physical and virtual network interfaces.*

---

### Wi-Fi (`wifi` / `wf`)

| Command / Alias | Arguments & Flags | Description |
| :--- | :--- | :--- |
| `nccli wifi scan` / `ls` | — | Scan nearby Wi-Fi access points with signal bars |
| `nccli wifi connect` / `con` | `<SSID> [-p, --password <PASS>]` | Connect to Wi-Fi (recommended: omit `-p` to use the hidden prompt) |
| `nccli wifi disconnect` / `dis` | — | Disconnect active Wi-Fi interface |
| `nccli wifi forget` / `rm` | `<SSID>` | Delete a saved Wi-Fi profile |
| `nccli wifi hotspot` / `hot` | `<SSID> <PASSWORD> [-b, --band <bg/a>]` | Start a local Wi-Fi hotspot (default band: `bg`) |
| `nccli wifi hotspot-edit` / `he` | `[-s, --ssid <SSID>] [-p, --password <PASS>]` | Edit saved hotspot SSID or password |
| `nccli wifi hotspot-show` / `hs` | — | Reveal the saved hotspot password |

> **Password note:**
> - For `wifi connect`, omit `-p` so `nccli` asks with a hidden prompt—passing `-p <PASS>` puts your password in shell history and the process list.
> - `wifi hotspot <SSID> <PASSWORD>` and `wifi hotspot-edit -p <PASS>` also take the password as a CLI argument, so be mindful of your shell history.
> - `wifi hotspot-show` prints the saved hotspot password in plain text to the terminal.

---

![dns](asset/dns.png)

### DNS (`dns`)

| Command / Alias | Arguments & Flags | Description |
| :--- | :--- | :--- |
| `nccli dns status` / `st` | — | Show active DNS mode, manager, and nameservers |
| `nccli dns set` | `<UUID> <SERVER>` | Set DNS IPs or preset (`cloudflare`, `google`, `quad9`, `adguard`) |
| `nccli dns reset` | `<UUID>` | Reset connection DNS back to automatic DHCP |
| `nccli dns global` / `g` | `[SERVER]` | View, set, or `clear` system-wide global DNS |
| `nccli dns flush` | `[-f, --full]` | Reload DNS configuration and flush cache |

*Changing DNS in `nmcli` takes way too many flags, so this wraps presets and per-connection DNS into one command.*

---

### Checkpoints (`checkpoint` / `cp`)

| Command / Alias | Arguments & Flags | Description |
| :--- | :--- | :--- |
| `nccli cp create` / `c` | `[DEVICE] [-t, --time <SECS>] [-f, --flag <FLAG>]` | Snapshot device(s) with an auto-rollback timer (default: `15`s) |
| `nccli cp list` / `ls` | — | List active checkpoints and remaining timeouts |
| `nccli cp rollback` / `rb` | `<ID>` | Roll back immediately to a checkpoint ID |
| `nccli cp delete` / `del` | `<ID / all>` | Destroy checkpoint(s) and keep your current changes |

*Useful whenever you're messing with live network settings and want an automatic safety net.*

---

## Status and limits

- **Platform:** Linux only; requires a running `NetworkManager` daemon.
- **Tested on:** Arch Linux (`NetworkManager 1.58.1-2`) — tested connections, devices, live speed monitor, Wi-Fi scan/connect/hotspot, DNS presets, and checkpoints.
- **Not built yet:** VPN management, declarative network profiles, QR code sharing, and an interactive TUI.

## Under the hood

- **D-Bus & Async:** [`zbus`](https://crates.io/crates/zbus) + [`tokio`](https://crates.io/crates/tokio)
- **CLI Parsing:** [`clap`](https://crates.io/crates/clap) (derive)
- **Terminal UI:** [`comfy-table`](https://crates.io/crates/comfy-table) + [`owo-colors`](https://crates.io/crates/owo-colors)

## Roadmap

- [ ] Terminal Wi-Fi QR code sharing
- [ ] Interactive TUI dashboard (`ratatui`)
- [ ] Native WireGuard & VPN profile management
- [ ] Declarative TOML network profiles

## License

Licensed under the [MIT License](LICENSE).

---

*Written in Rust: your Wi-Fi might still drop, but at least the CLI won't segfault while telling you about it.*

*AI disclosure: Used AI for research, reading documentation, Readme, git commit massage and debugging. The project idea and core code logic are my own, and the D-Bus proxy code under `src/nm/` was generated with `zbus-xmlgen`.*