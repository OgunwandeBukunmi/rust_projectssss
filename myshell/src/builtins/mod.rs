
pub mod cd;
pub mod pwd;
pub mod echo;
pub mod export;
pub mod command_type;
pub mod exit;

pub fn is_builtin(command: &str) -> bool {
    matches!(
        command,
        "cd" | "pwd" | "echo" | "export" | "type" | "exit"
    )
}

pub fn execute(command: &str, args: &[&str]) -> bool {
    match command {
        "cd" => cd::run(args),
        "pwd" => pwd::run(),
        "echo" => echo::run(args),
        "export" => export::run(args),
        "type" => command_type::run(args),
        "exit" => exit::run(),
        _ => false,
    }
}
