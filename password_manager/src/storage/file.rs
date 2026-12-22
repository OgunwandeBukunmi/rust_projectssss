use std::fs;
use crate::models::PasswordEntry;

const FILE_PATH: &str = "passwords.json";

pub fn load_passwords() -> Vec<PasswordEntry> {
    let data = fs::read_to_string(FILE_PATH);

    match data {
        Ok(content) => {
            serde_json::from_str(&content).unwrap_or(vec![])
        }

        Err(_) => vec![],
    }
}

pub fn save_passwords(passwords: &Vec<PasswordEntry>) {
    let json = serde_json::to_string_pretty(passwords).unwrap();

    fs::write(FILE_PATH, json).unwrap();
}