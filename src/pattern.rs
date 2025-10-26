#[derive(Debug, PartialEq)]
pub enum Pattern {
    Literal(char),
    AnyDigit,
    AnyWord,
    PositiveCharGroup(String),
    NegativeCharGroup(String),
}

pub fn parse_pattern(raw: &str) -> Vec<Pattern> {
    let mut chars = raw.chars().peekable();
    let mut patterns = Vec::new();

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    match next {
                        'd' => patterns.push(Pattern::AnyDigit),
                        'w' => patterns.push(Pattern::AnyWord),
                        other => patterns.push(Pattern::Literal(other)),
                    }
                }
            }
            '[' => {
                let mut neg = false;
                if let Some('^') = chars.peek() {
                    neg = true;
                    chars.next();
                }

                let mut group = String::new();
                while let Some(ch) = chars.next() {
                    if ch == ']' { break; }
                    group.push(ch);
                }

                if neg {
                    patterns.push(Pattern::NegativeCharGroup(group));
                } else {
                    patterns.push(Pattern::PositiveCharGroup(group));
                }
            }
            _ => patterns.push(Pattern::Literal(c)),
        }
    }

    patterns
}
