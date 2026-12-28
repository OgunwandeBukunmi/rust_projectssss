
use std::env;

pub fn tokenize(input: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;

    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut token_started = false;

    while i < chars.len() {
        let character = chars[i];

        match quote {
            Some(quote_char) => {
                if character == quote_char {
                    quote = None;
                } else if quote_char == '"' && character == '$' {
                    current.push_str(&expand_variable(&chars, &mut i)?);
                } else {
                    current.push(character);
                }
            }

            None => {
                match character {
                    '"' | '\'' => {
                        quote = Some(character);
                        token_started = true;
                    }

                    ' ' | '\t' => {
                        if token_started {
                            tokens.push(current.clone());
                            current.clear();
                            token_started = false;
                        }
                    }

                    '$' => {
                        current.push_str(&expand_variable(&chars, &mut i)?);
                        token_started = true;
                    }

                    _ => {
                        current.push(character);
                        token_started = true;
                    }
                }
            }
        }

        i += 1;
    }

    if quote.is_some() {
        return Err("Unclosed quotation mark".to_string());
    }

    if token_started {
        tokens.push(current);
    }

    Ok(tokens)
}

fn expand_variable(chars: &[char], index: &mut usize) -> Result<String, String> {
    *index += 1;

    if *index >= chars.len() {
        return Ok("$".to_string());
    }

    let mut name = String::new();

    if chars[*index] == '{' {
        *index += 1;

        while *index < chars.len() && chars[*index] != '}' {
            name.push(chars[*index]);
            *index += 1;
        }

        if *index >= chars.len() {
            return Err("Unclosed variable expansion".to_string());
        }
    } else {
        while *index < chars.len()
            && (chars[*index].is_alphanumeric() || chars[*index] == '_')
        {
            name.push(chars[*index]);
            *index += 1;
        }

        *index -= 1;
    }

    if name.is_empty() {
        return Ok("$".to_string());
    }

    Ok(env::var(&name).unwrap_or_default())
}
