const test_markup: &str = r#"
# I dont get exactly what is going on now

*I need to be smarter about this now*

**What is this**

# This is ass
"#;


fn parse_inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();

    let mut result = String::new();

    let mut i = 0;

    while i < chars.len() {

        // bold
        if i + 1 < chars.len()
            && chars[i] == '*'
            && chars[i + 1] == '*'
        {
            i += 2;

            let mut bold_text = String::new();

            while i + 1 < chars.len()
                && !(chars[i] == '*' && chars[i + 1] == '*')
            {
                bold_text.push(chars[i]);

                i += 1;
            }

            result.push_str(&format!(
                "<strong>{}</strong>",
                bold_text
            ));

            i += 2;
        }

        // italic
        else if chars[i] == '*' {

            i += 1;

            let mut italic_text = String::new();

            while i < chars.len()
                && chars[i] != '*'
            {
                italic_text.push(chars[i]);

                i += 1;
            }

            result.push_str(&format!(
                "<em>{}</em>",
                italic_text
            ));

            i += 1;
        }

        // ---------- NORMAL TEXT ----------
        else {
            result.push(chars[i]);

            i += 1;
        }
    }

    result
}

fn parse_line(line: &str) -> String {

    if line.starts_with("# ") {

        let text = line.trim_start_matches("# ");

        format!("<h1>{}</h1>", parse_inline(text))
    }

    else {

        format!("<p>{}</p>", parse_inline(line))
    }
}
fn main() {

    let mut lines = test_markup.lines();

    for line in lines{
     let result =  parse_line(line);
     println!("{result}")
        
    }
   
}
