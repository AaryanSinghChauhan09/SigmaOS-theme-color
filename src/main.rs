//! sigmaos-theme-color CLI — SigmaOS palette engine front-end.
//!
//! Lists presets, renders GTK CSS or Hyprland color configs for a preset,
//! or computes WCAG contrast between two hex colors.
//!
//! Usage:
//!   sigmaos-theme-color --list
//!   sigmaos-theme-color <preset> [--css|--hyprland]
//!   sigmaos-theme-color --contrast <#hex> <#hex>

use sigmaos_theme_color::{Palette, RgbColor};
use std::env;

const USAGE: &str =
    "usage: sigmaos-theme-color --list | <preset> [--css|--hyprland] | --contrast <#hex> <#hex>";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn preset_named(name: &str) -> Option<Palette> {
    match name {
        "catppuccin-mocha" | "catppuccin_mocha" => Some(Palette::catppuccin_mocha()),
        "mint-emerald" | "mint_emerald" => Some(Palette::mint_emerald()),
        "arch-minimal" | "arch_minimal" => Some(Palette::arch_minimal()),
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    match args[0].as_str() {
        "--list" | "-l" => {
            println!("catppuccin-mocha\nmint-emerald\narch-minimal");
        }
        "--contrast" => {
            if args.len() != 3 {
                usage();
            }
            let a = RgbColor::parse_hex(&args[1]).unwrap_or_else(|e| {
                eprintln!("sigmaos-theme-color: {e}");
                std::process::exit(1);
            });
            let b = RgbColor::parse_hex(&args[2]).unwrap_or_else(|e| {
                eprintln!("sigmaos-theme-color: {e}");
                std::process::exit(1);
            });
            println!("{:.2}:1", a.contrast_ratio(&b));
        }
        "-h" | "--help" => help(),
        name => {
            let Some(palette) = preset_named(name) else {
                eprintln!("sigmaos-theme-color: unknown preset '{name}' (try --list)");
                std::process::exit(1);
            };
            let format = args.get(1).map(String::as_str).unwrap_or("--css");
            match format {
                "--css" => print!("{}", palette.render_css()),
                "--hyprland" => print!("{}", palette.render_hyprland()),
                _ => usage(),
            }
        }
    }
}
