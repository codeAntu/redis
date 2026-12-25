
const LINE: &str = "SET name value ";

#[derive(Debug)]
enum Token {
    Keyword(Keywords),
    Name(String),
    Value(String),
}

#[derive(Debug)]
enum Keywords {
    Set,
    Get,
    Del,
}

fn main() {
    println!("{}", LINE);

    let tokens: Vec<Token> = match parser(LINE) {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    println!("{:?}", tokens);
}

fn parser(line: &str) -> Result<Vec<Token>, String> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut iter = line.split_whitespace();

    match iter.next() {
        Some("SET") => tokens.push(Token::Keyword(Keywords::Set)),
        Some("GET") => tokens.push(Token::Keyword(Keywords::Get)),
        Some("DEL") => tokens.push(Token::Keyword(Keywords::Del)),
        _ => return Err("No command found".to_string()),
    }

    if let Some(name) = iter.next() {
        tokens.push(Token::Name(name.to_string()));
    } else {
        return Err("No name found".to_string());
    }

    if let Some(value) = iter.next() {
        tokens.push(Token::Value(value.to_string()));
    } else {
        return Err("No value found".to_string());
    }

    Ok(tokens)
}
