pub fn from_camel_case(s: &str) -> String {
    let mut out = "".to_owned();
    for (i, c) in s.chars().enumerate() {
        if i == 0 {
            out = c.to_lowercase().to_string();
        } else if c.is_uppercase() {
            out = format!("{}_{}", out, c.to_lowercase());
        } else {
            out = format!("{}{}", out, c);
        }
    }
    out
}

pub fn to_camel_case(s: &str) -> String {
    s.split("_").map(|word| format!("{}{}", word.chars().nth(0).unwrap().to_uppercase(), &word[1..])).collect()
}