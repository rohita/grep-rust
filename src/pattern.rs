#[derive(Debug, PartialEq)]
pub enum Pattern {
    Literal(char),
    AnyDigit,
    AnyWord,
    PositiveCharGroup(String),
    NegativeCharGroup(String),
}

#[derive(Debug, PartialEq)]
pub struct PatternExpr {
    pub anchored_start: bool,
    pub anchored_end: bool,
    pub tokens: Vec<Pattern>,
}

pub fn parse_pattern(raw: &str) -> PatternExpr {
    let mut chars = raw.chars().peekable();
    let mut anchored_start = false;
    let mut anchored_end = false;
    let mut tokens = Vec::new();

    if matches!(chars.peek(), Some('^')) {
        anchored_start = true;
        chars.next();
    }

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    match next {
                        'd' => tokens.push(Pattern::AnyDigit),
                        'w' => tokens.push(Pattern::AnyWord),
                        other => tokens.push(Pattern::Literal(other)),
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
                    tokens.push(Pattern::NegativeCharGroup(group));
                } else {
                    tokens.push(Pattern::PositiveCharGroup(group));
                }
            }

            '$' => {
                // Only treat as end anchor if it appears at the end,
                // i.e., no more meaningful tokens follow.
                if chars.peek().is_none() {
                    anchored_end = true;
                } else {
                    tokens.push(Pattern::Literal('$'));
                }
            }

            _ => tokens.push(Pattern::Literal(c)),
        }
    }

    PatternExpr {
        anchored_start,
        anchored_end,
        tokens,
    }
}
