
use std::env;
use std::path::PathBuf;

use super::is_builtin;

pub fn run(args: &[&str]) -> bool {
    if args.is_empty() {
        eprintln!("type: expected a command name");
        return false;
    }

    for name in args {
        if is_builtin(name) {
            println!("{} is a shell builtin", name);
        } else if find_external(name).is_some() {
            println!("{} is an external command", name);
        } else {
            println!("{}: not found", name);
        }
    }

    false
}

fn find_external(name: &str) -> Option<PathBuf> {
    let path_variable = env::var_os("PATH")?;

    #[cfg(windows)]
    let extensions: Vec<String> = env::var("PATHEXT")
        .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string())
        .split(';')
        .map(|ext| ext.to_string())
        .collect();

    #[cfg(not(windows))]
    let extensions = vec![String::new()];
    
    for directory in env::split_paths(&path_variable) {
        for extension in &extensions {
            let filename = if extension.is_empty()
                || name.to_lowercase().ends_with(&extension.to_lowercase())
            {
                name.to_string()
            } else {
                format!("{}{}", name, extension)
            };

            let candidate = directory.join(filename);

            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}
