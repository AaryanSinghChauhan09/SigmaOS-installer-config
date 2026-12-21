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

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-sigmaos-repo-add](https://github.com/AaryanSinghChauhan09/SigmaOS-repo-add)
- [SigmaOS-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer)
