// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Installer Config CLI

use installer_config::{
    Bootloader, DesktopEnvironment, DiskConfig, FilesystemType, InstallConfig, Installer,
    NetworkConfig,
};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    Installer::state_path()
}

fn load() -> Installer {
    let path = state_path();
    if path.exists() {
        if let Ok(i) = Installer::load_from(&path) {
            return i;
        }
    }
    Installer::new()
}

fn save(i: &Installer) -> Result<(), String> {
    i.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-installer-config <command> [args]");
    eprintln!("commands:");
    eprintln!("  init-config <hostname> <username>");
    eprintln!("  add-disk <device> <mount> <fs>");
    eprintln!("  set-network <interface> <type>");
    eprintln!("  set-bootloader <bootloader>");
    eprintln!("  set-desktop <desktop>");
    eprintln!("  add-package <package>");
    eprintln!("  set-locale <locale>");
    eprintln!("  set-timezone <timezone>");
    eprintln!("  show-config");
    eprintln!("  export-fstab           print fstab for configured disks");
    eprintln!("  save");
    eprintln!("  load");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut installer = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "init-config" => {
                if args.len() != 3 {
                    return Err(
                        "usage: sigmaos-installer-config init-config <hostname> <username>".into(),
                    );
                }
                let cfg = InstallConfig {
                    hostname: args[1].clone(),
                    username: args[2].clone(),
                    disk_configs: vec![],
                    network_config: NetworkConfig {
                        interface: "eth0".into(),
                        ip_type: "dhcp".into(),
                        ip_address: None,
                        gateway: None,
                        dns: vec![],
                    },
                    bootloader: Bootloader::SystemdBoot,
                    desktop_environment: DesktopEnvironment::None,
                    extra_packages: vec![],
                    locale: "en_US.UTF-8".into(),
                    timezone: "UTC".into(),
                };
                installer.set_config(cfg).map_err(|e| e.to_string())?;
                save(&installer)?;
                println!(
                    "initialized config: hostname={}, username={}",
                    args[1], args[2]
                );
            }
            "add-disk" => {
                if args.len() != 4 {
                    return Err(
                        "usage: sigmaos-installer-config add-disk <device> <mount> <fs>".into(),
                    );
                }
                installer
                    .add_disk(DiskConfig {
                        device: args[1].clone(),
                        filesystem: FilesystemType::parse(&args[3])?,
                        mount_point: args[2].clone(),
                        size_mb: None,
                    })
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("added disk: {} mounted at {}", args[1], args[2]);
            }
            "set-network" => {
                if args.len() != 3 {
                    return Err(
                        "usage: sigmaos-installer-config set-network <interface> <type>".into(),
                    );
                }
                match args[2].to_lowercase().as_str() {
                    "dhcp" | "static" => {}
                    other => {
                        return Err(format!(
                            "unknown network type '{other}' (expected: dhcp, static)"
                        ))
                    }
                }
                installer
                    .set_network(NetworkConfig {
                        interface: args[1].clone(),
                        ip_type: args[2].clone(),
                        ip_address: None,
                        gateway: None,
                        dns: vec![],
                    })
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("set network: {} ({})", args[1], args[2]);
            }
            "set-bootloader" => {
                if args.len() != 2 {
                    return Err(
                        "usage: sigmaos-installer-config set-bootloader <bootloader>".into(),
                    );
                }
                installer
                    .set_bootloader(Bootloader::parse(&args[1])?)
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("set bootloader: {}", args[1]);
            }
            "set-desktop" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-installer-config set-desktop <desktop>".into());
                }
                installer
                    .set_desktop(DesktopEnvironment::parse(&args[1])?)
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("set desktop: {}", args[1]);
            }
            "add-package" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-installer-config add-package <package>".into());
                }
                installer
                    .add_package(args[1].clone())
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("added package: {}", args[1]);
            }
            "set-locale" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-installer-config set-locale <locale>".into());
                }
                installer
                    .set_locale(args[1].clone())
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("set locale: {}", args[1]);
            }
            "set-timezone" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-installer-config set-timezone <timezone>".into());
                }
                installer
                    .set_timezone(args[1].clone())
                    .map_err(|e| e.to_string())?;
                save(&installer)?;
                println!("set timezone: {}", args[1]);
            }
            "show-config" => {
                println!("{}", installer.config_display());
            }
            "export-fstab" => {
                let cfg = installer
                    .get_config()
                    .ok_or("no configuration loaded — run init-config first")?;
                print!("{}", cfg.to_fstab());
            }
            "save" => {
                save(&installer)?;
                println!("saved config to {}", state_path().display());
            }
            "load" => {
                installer = Installer::load_from(&state_path()).map_err(|e| e.to_string())?;
                println!("loaded config from {}", state_path().display());
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-installer-config: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
