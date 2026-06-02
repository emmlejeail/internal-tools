use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use colored::Colorize;

#[derive(Parser)]
#[command(
    name = "envdiff",
    about = "Compare two .env files and show what changed",
    version
)]
struct Cli {
    /// First .env file (the "before")
    file_a: PathBuf,
    /// Second .env file (the "after")
    file_b: PathBuf,
    /// Hide values and only show which keys changed
    #[arg(short, long)]
    keys_only: bool,
}

fn parse_env(content: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_string();
            let value = strip_quotes(value.trim());
            map.insert(key, value);
        }
    }
    map
}

fn strip_quotes(s: &str) -> String {
    if (s.starts_with('"') && s.ends_with('"'))
        || (s.starts_with('\'') && s.ends_with('\''))
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

fn mask(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    format!("{}***", &value[..value.len().min(2)])
}

fn main() {
    let cli = Cli::parse();

    let content_a = fs::read_to_string(&cli.file_a).unwrap_or_else(|e| {
        eprintln!("error: cannot read {}: {}", cli.file_a.display(), e);
        process::exit(2);
    });
    let content_b = fs::read_to_string(&cli.file_b).unwrap_or_else(|e| {
        eprintln!("error: cannot read {}: {}", cli.file_b.display(), e);
        process::exit(2);
    });

    let env_a = parse_env(&content_a);
    let env_b = parse_env(&content_b);

    let mut has_diff = false;

    // Keys removed (in A but not B)
    for (key, val_a) in &env_a {
        if !env_b.contains_key(key) {
            has_diff = true;
            if cli.keys_only {
                println!("{} {}", "-".red(), key.red());
            } else {
                println!("{} {}={}", "-".red(), key.red(), val_a.red());
            }
        }
    }

    // Keys added (in B but not A)
    for (key, val_b) in &env_b {
        if !env_a.contains_key(key) {
            has_diff = true;
            if cli.keys_only {
                println!("{} {}", "+".green(), key.green());
            } else {
                println!("{} {}={}", "+".green(), key.green(), val_b.green());
            }
        }
    }

    // Keys present in both but value changed
    for (key, val_b) in &env_b {
        if let Some(val_a) = env_a.get(key) {
            if val_a != val_b {
                has_diff = true;
                if cli.keys_only {
                    println!("{} {}", "~".yellow(), key.yellow());
                } else {
                    println!(
                        "{} {}  {} -> {}",
                        "~".yellow(),
                        key.yellow(),
                        mask(val_a).dimmed(),
                        mask(val_b).yellow()
                    );
                }
            }
        }
    }

    if !has_diff {
        println!("{}", "No differences found.".dimmed());
        process::exit(0);
    }

    process::exit(1);
}
