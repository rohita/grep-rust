#[derive(Debug, PartialEq)]
pub enum Pattern {
    Literal(char),
    AnyDigit,                   // \d
    AnyWord,                    // \w
    AnyChar,                    // .
    PositiveCharGroup(String),  // [..]
    NegativeCharGroup(String),  // [^..]
    OneOrMore(Box<Pattern>),    // +
    ZeroOrMore(Box<Pattern>),   // ?
    ZeroOrOne(Box<Pattern>),    // *
}

impl Pattern {
    pub fn is_qualifier(&self) -> bool {
        match self {
            Pattern::OneOrMore(_) | Pattern::ZeroOrMore(_) | Pattern::ZeroOrOne(_) => true,
            _ => false,
        }
    }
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
        let token = match c {
            '\\' => match chars.next() {
                Some('d') => Pattern::AnyDigit,
                Some('w') => Pattern::AnyWord,
                Some(other) => Pattern::Literal(other),
                None => Pattern::Literal('\\'),
            },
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
                    Pattern::NegativeCharGroup(group)
                } else {
                    Pattern::PositiveCharGroup(group)
                }
            }
            '$' => {
                // Only treat as end anchor if it appears at the end,
                // i.e., no more meaningful tokens follow.
                if chars.peek().is_none() {
                    anchored_end = true;
                    continue;
                } else {
                    Pattern::Literal('$')
                }
            }
            '.' => Pattern::AnyChar,
            _ => Pattern::Literal(c),
        };

        // Check for quantifier
        let token = match chars.peek() {
            Some('+') => {
                chars.next();
                Pattern::OneOrMore(Box::new(token))
            }
            Some('*') => {
                chars.next();
                Pattern::ZeroOrMore(Box::new(token))
            }
            Some('?') => {
                chars.next();
                Pattern::ZeroOrOne(Box::new(token))
            }
            _ => token,
        };

        tokens.push(token);
    }

    PatternExpr {
        anchored_start,
        anchored_end,
        tokens,
    }
}
