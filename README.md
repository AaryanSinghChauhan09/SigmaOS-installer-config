# SigmaOS-installer-config

SigmaOS installer configuration and orchestration.

## Description

SigmaOS component for configuring and orchestrating SigmaOS installations. Provides CLI commands to set hostname, username, disk configuration, network settings, bootloader, desktop environment, and package selection.

## Features

- Disk configuration with multiple filesystems (Ext4, Btrfs, Xfs, Reiserfs, F2fs)
- Network configuration (DHCP/static IP)
- Bootloader selection (systemd-boot, GRUB)
- Desktop environment selection (Gnome, Plasma, Xfce, i3, Hyprland)
- Package selection
- Locale and timezone configuration
- JSON persistence at `$XDG_STATE_HOME/sigmaos/installer-config.json`

## Usage

```bash
# Initialize config
sigmaos-installer-config init-config sigmaos user

# Add disk
sigmaos-installer-config add-disk /dev/sda / ext4

# Set network
sigmaos-installer-config set-network eth0 dhcp

# Set bootloader
sigmaos-installer-config set-bootloader systemd-boot

# Set desktop
sigmaos-installer-config set-desktop hyprland

# Show config
sigmaos-installer-config show-config

# Save config
sigmaos-installer-config save
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
- [SigmaOS-repo-add](https://github.com/AaryanSinghChauhan09/SigmaOS-repo-add) — Add packages to a local pacman repository. Build repository database and manage local packages. Inspired by Arch Linux repo-add.
- [SigmaOS-live-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer) — System installer and Debian-style declarative preseed planner
