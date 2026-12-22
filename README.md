<div align="center">
  <img src="data/icons/hicolor/scalable/apps/io.github.vinsofc.waitline.svg" width="128" height="128" alt="Waitline Icon" />

  <h1>Waitline</h1>

  <p>
    <strong>A native GNOME desktop utility for calculating file transfer ETAs.</strong>
  </p>

  <p>
    <a href="https://github.com/vinsofc/waitline/releases/latest">
      <img src="https://img.shields.io/github/v/release/vinsofc/waitline?style=flat-square&color=3584e4" alt="Latest Release" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/github/license/vinsofc/waitline?style=flat-square&color=2ec27e" alt="License" />
    </a>
    <a href="https://github.com/vinsofc/waitline">
      <img src="https://img.shields.io/badge/Arch%20Linux-PKGBUILD-1793d1?style=flat-square&logo=arch-linux&logoColor=white" alt="Arch Linux" />
    </a>
  </p>

  <p>
    <a href="#features">Features</a> •
    <a href="#screenshots">Screenshots</a> •
    <a href="#installation-guide">Installation</a> •
    <a href="#build-from-source">Build from Source</a> •
  </p>
</div>

<br />

## Screenshots

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="data/screenshots/waitline-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="data/screenshots/waitline-light.png" />
    <img src="data/screenshots/waitline-light.png" alt="Waitline Screenshot" width="720" />
  </picture>
</div>

## Features

| Feature | Description |
| :--- | :--- |
| **Dual Unit Support** | Calculate accurate transfer times across binary (`GiB`/`MiB`) and decimal (`GB`/`MB`) file sizes. |
| **Speed Conversion** | Convert measured transfer speeds into rated network speeds (`Mbps`). |
| **Native GNOME UI** | Clean, uncluttered GTK4 and Libadwaita interface that follows system light/dark themes. |
| **Lightweight** | Fast startup and minimal memory footprint. |

# Installation Guide

Waitline can be installed on Arch Linux using `makepkg`, or built from source on any other Linux distribution with Rust, GTK4, and Libadwaita development libraries.

## Arch Linux (and Arch-based distros)

Clone the repository into a temporary directory and build the package with `makepkg`:

```bash
git clone https://github.com/vinsofc/waitline.git /tmp/waitline
cd /tmp/waitline
makepkg -si
```

Clean up the build folder afterward:

```bash
cd ~
rm -rf /tmp/waitline
```

### Uninstall (Arch Linux)

```bash
sudo pacman -Rns waitline waitline-debug
```

## Build from Source

### 1. Install Dependencies

**Ubuntu / Debian:**

```bash
sudo apt update
sudo apt install cargo rustc libgtk-4-dev libadwaita-1-dev build-essential pkg-config
```

**Fedora:**

```bash
sudo dnf install cargo rust gtk4-devel libadwaita-devel gcc pkgconf-pkg-config
```

**openSUSE (Tumbleweed / Leap):**

```bash
sudo zypper install cargo rust gtk4-devel libadwaita-devel gcc pkg-config
```

### 2. Download and Build

```bash
git clone https://github.com/vinsofc/waitline.git
cd waitline
cargo build --release --locked
```

### 3. Install

Install the binary, `.desktop` entry, and icon:

```bash
install -Dm755 target/release/waitline /usr/local/bin/waitline
install -Dm644 data/io.github.vinsofc.waitline.desktop /usr/local/share/applications/io.github.vinsofc.waitline.desktop
install -Dm644 data/icons/hicolor/scalable/apps/io.github.vinsofc.waitline.svg /usr/local/share/icons/hicolor/scalable/apps/io.github.vinsofc.waitline.svg
```

### Uninstall (Source Install)

```bash
rm -f /usr/local/bin/waitline \
      /usr/local/share/applications/io.github.vinsofc.waitline.desktop \
      /usr/local/share/icons/hicolor/scalable/apps/io.github.vinsofc.waitline.svg
```