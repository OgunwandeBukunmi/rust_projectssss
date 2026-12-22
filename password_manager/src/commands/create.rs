use crate::models::PasswordEntry;
use crate::password::generator::generate_password;
use crate::storage::file::{load_passwords, save_passwords};

pub fn create(name: String, length: usize) {
    let password = generate_password(length);

    let entry = PasswordEntry {
        name,
        password :password.clone(),
    };

    let mut passwords = load_passwords();

    passwords.push(entry);

    save_passwords(&passwords);

    println!("Password created successfully!, {password}");
}