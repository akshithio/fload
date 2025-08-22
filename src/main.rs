use anyhow::{anyhow, Result};
use clap::Parser;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "fload",
    about = "Load local fonts into your project",
    version = "0.1.0"
)]
struct Args {
    font_name: String,

    #[arg(short, long)]
    fonts_dir: Option<String>,

    #[arg(short, long)]
    target: Option<String>,

    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("Searching for fonts matching: {}", args.font_name);
    }

    let font_dirs = get_system_font_directories();

    let mut search_dirs = font_dirs;
    if let Some(custom_dir) = &args.fonts_dir {
        search_dirs.push(PathBuf::from(custom_dir));
    }

    let matching_fonts = find_matching_fonts(&args.font_name, &search_dirs, args.verbose)?;

    if matching_fonts.is_empty() {
        println!("No fonts found matching '{}'", args.font_name);
        return Ok(());
    }

    let target_dir = match &args.target {
        Some(dir) => PathBuf::from(dir),
        None => std::env::current_dir()?,
    };

    let fonts_target = find_or_create_fonts_dir(&target_dir, args.verbose)?;

    copy_fonts(&matching_fonts, &fonts_target, args.verbose)?;

    println!(
        "Successfully copied {} font files to {}",
        matching_fonts.len(),
        fonts_target.display()
    );

    Ok(())
}

fn get_system_font_directories() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if cfg!(target_os = "macos") {
        dirs.extend_from_slice(&[
            PathBuf::from("/Library/Fonts"),
            PathBuf::from("/System/Library/Fonts"),
        ]);

        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("Library/Fonts"));
        }
    }

    if cfg!(target_os = "windows") {
        dirs.push(PathBuf::from("C:\\Windows\\Fonts"));

        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("AppData\\Local\\Microsoft\\Windows\\Fonts"));
        }
    }

    if cfg!(target_os = "linux") {
        dirs.extend_from_slice(&[
            PathBuf::from("/usr/share/fonts"),
            PathBuf::from("/usr/local/share/fonts"),
        ]);

        if let Some(home) = dirs::home_dir() {
            dirs.extend_from_slice(&[home.join(".fonts"), home.join(".local/share/fonts")]);
        }
    }

    dirs.into_iter().filter(|dir| dir.exists()).collect()
}

fn find_matching_fonts(
    font_name: &str,
    search_dirs: &[PathBuf],
    verbose: bool,
) -> Result<Vec<PathBuf>> {
    let search_patterns = generate_font_search_patterns(font_name);

    if verbose && search_patterns.len() > 1 {
        println!("Trying patterns: {}", search_patterns.join(", "));
    }

    let mut matching_fonts = Vec::new();
    let font_extensions = ["ttf", "otf", "woff", "woff2", "eot"];

    for pattern in &search_patterns {
        let regex = Regex::new(&format!(r"(?i){}", regex::escape(pattern)))?;
        let mut pattern_matches = Vec::new();

        for dir in search_dirs {
            if verbose && pattern == &search_patterns[0] {
                println!("Searching in: {}", dir.display());
            }

            if !dir.exists() {
                if verbose && pattern == &search_patterns[0] {
                    println!("Directory doesn't exist: {}", dir.display());
                }
                continue;
            }

            for entry in WalkDir::new(dir)
                .follow_links(true)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let path = entry.path();

                if let Some(extension) = path.extension() {
                    let ext_str = extension.to_string_lossy().to_lowercase();
                    if font_extensions.contains(&ext_str.as_str()) {
                        if let Some(filename) = path.file_name() {
                            let filename_str = filename.to_string_lossy();
                            if regex.is_match(&filename_str) {
                                pattern_matches.push(path.to_path_buf());
                                if verbose {
                                    println!("Found: {} (pattern: {})", path.display(), pattern);
                                }
                            }
                        }
                    }
                }
            }
        }

        matching_fonts.extend(pattern_matches);
    }

    let mut font_map: HashMap<String, PathBuf> = HashMap::new();
    for font_path in matching_fonts {
        if let Some(filename) = font_path.file_name() {
            let key = filename.to_string_lossy().to_lowercase();
            font_map.insert(key, font_path);
        }
    }

    let mut unique_fonts: Vec<PathBuf> = font_map.into_values().collect();
    unique_fonts.sort();

    Ok(unique_fonts)
}

fn generate_font_search_patterns(font_name: &str) -> Vec<String> {
    let mut patterns = Vec::new();

    patterns.push(font_name.to_string());

    if font_name.contains(' ') {
        let words: Vec<&str> = font_name.split_whitespace().collect();

        patterns.push(words.join(""));

        patterns.push(words.join("-"));

        patterns.push(words.join("_"));

        let camel_case = words
            .iter()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                    }
                }
            })
            .collect::<String>();
        if camel_case != words.join("") {
            patterns.push(camel_case);
        }

        let lowercase_concat = words.join("").to_lowercase();
        if !patterns
            .iter()
            .any(|p| p.to_lowercase() == lowercase_concat)
        {
            patterns.push(lowercase_concat);
        }

        if words.len() > 1 {
            patterns.push(words[0].to_string());
        }

        if words.len() > 2 {
            patterns.push(format!("{}{}", words[0], words.last().unwrap()));
            patterns.push(format!("{}-{}", words[0], words.last().unwrap()));
            patterns.push(format!("{}_{}", words[0], words.last().unwrap()));
        }
    }

    let mut unique_patterns = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for pattern in patterns {
        let lower = pattern.to_lowercase();
        if seen.insert(lower) {
            unique_patterns.push(pattern);
        }
    }

    unique_patterns
}

fn find_or_create_fonts_dir(target_dir: &Path, verbose: bool) -> Result<PathBuf> {
    let font_dir_names = [
        "fonts",
        "assets/fonts",
        "public/fonts",
        "static/fonts",
        "src/assets/fonts",
    ];

    for dir_name in &font_dir_names {
        let potential_dir = target_dir.join(dir_name);
        if potential_dir.exists() && potential_dir.is_dir() {
            if verbose {
                println!(
                    "Found existing fonts directory: {}",
                    potential_dir.display()
                );
            }
            return Ok(potential_dir);
        }
    }

    let new_fonts_dir = target_dir.join("fonts");

    if verbose {
        println!("Creating fonts directory: {}", new_fonts_dir.display());
    }

    fs::create_dir_all(&new_fonts_dir)
        .map_err(|e| anyhow!("Failed to create fonts directory: {}", e))?;

    Ok(new_fonts_dir)
}

fn copy_fonts(fonts: &[PathBuf], target_dir: &Path, verbose: bool) -> Result<()> {
    for font_path in fonts {
        if let Some(filename) = font_path.file_name() {
            let target_path = target_dir.join(filename);

            if verbose {
                println!(
                    "Copying {} to {}",
                    font_path.display(),
                    target_path.display()
                );
            }

            fs::copy(font_path, &target_path)
                .map_err(|e| anyhow!("Failed to copy {}: {}", font_path.display(), e))?;
        }
    }
    Ok(())
}
