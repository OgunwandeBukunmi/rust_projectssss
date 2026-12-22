use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct PasswordEntry {
    pub name: String,
    pub password: String,
}