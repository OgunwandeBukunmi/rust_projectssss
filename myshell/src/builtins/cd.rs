use std::env;

pub fn run(args: &[&str]) -> bool {
    let destination = match args.first() {
        Some(path) => *path,

        None => {
            match env::var("USERPROFILE")
                .or_else(|_| env::var("HOME"))
            {
                Ok(home) => {
                    return change_directory(&home);
                }

                Err(_) => {
                    eprintln!("cd: home directory not found");
                    return false;
                }
            }
        }
    };

    change_directory(destination)
}

fn change_directory(path: &str) -> bool {
   match env::set_current_dir(path) {
    Ok(()) => false,
    Err(error) => {
        eprintln!("cd: {}", error);
        false
    }
}
}
