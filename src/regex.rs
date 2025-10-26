
enum Pattern {
    Literal(char),
    AnyDigit,
    AnyWord,
}

impl Pattern {
    pub fn from_raw(raw: &str) -> Self {
        match raw {
            "\\d" => Self::AnyDigit,
            "\\w" => Self::AnyWord,
            s if s.chars().count() == 1 => {
                Self::Literal(s.chars().next().unwrap())
            }
            _ => panic!("Unhandled pattern: {}", raw),
        }
    }
}

pub fn match_pattern(input: &str, pattern: &str) -> bool {
    match Pattern::from_raw(pattern) {
        Pattern::Literal(c) => input.contains(c),
        Pattern::AnyDigit => input.chars().any(|ch| ch.is_ascii_digit()),
        Pattern::AnyWord => input.chars().any(|ch| ch.is_ascii_alphanumeric() || ch == '_'),
    }
}