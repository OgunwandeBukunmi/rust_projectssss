use crate::storage::file::load_passwords;

pub fn view(name: String) {
    let passwords = load_passwords();

    let found = passwords.iter().find(|p| p.name == name);

    match found {
        Some(entry) => {
            println!("Name: {}", entry.name);
            println!("Password: {}", entry.password);
        }

        None => {
            println!("Password not found");
        }
    }
}