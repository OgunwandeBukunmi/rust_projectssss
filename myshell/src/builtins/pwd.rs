use std::env;

pub fn run() -> bool {
    match env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
        }

        Err(error) => {
            eprintln!("pwd: {}", error);
        }
    }

    false
}
