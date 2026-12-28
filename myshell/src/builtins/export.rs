
use std::env;

pub fn run(args: &[&str]) -> bool {
    if args.is_empty() {
        eprintln!("export: expected KEY=VALUE");
        return false;
    }

    for argument in args {
        match argument.split_once('=') {
            Some((key, value)) => {
                if key.is_empty() {
                    eprintln!("export: invalid variable name");
                    continue;
                }

                unsafe {
                    env::set_var(key, value);
                }

                println!("Exported {}={}", key, value);
            }

            None => {
                eprintln!("export: invalid assignment '{}'", argument);
            }
        }
    }

    false
}
