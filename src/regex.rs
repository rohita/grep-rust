
enum Pattern {
    Literal(char),
    AnyDigit,
    AnyWord,
    PositiveCharGroup(String),
    NegativeCharGroup(String),
}

impl Pattern {
    pub fn from_raw(raw: &str) -> Self {
        match raw {
            "\\d" => Self::AnyDigit,
            "\\w" => Self::AnyWord,

            // Negative char group: [^...]
            s if s.starts_with("[^") && s.ends_with(']') && s.len() > 3 => {
                let inner = &s[2..s.len() - 1];
                Self::NegativeCharGroup(inner.to_string())
            }

            // Positive char group: [...]
            s if s.starts_with('[') && s.ends_with(']') && s.len() > 2 => {
                let inner = &s[1..s.len() - 1];
                Self::PositiveCharGroup(inner.to_string())
            }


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
        Pattern::PositiveCharGroup(group) => input.chars().any(|ch| group.contains(ch)),
        Pattern::NegativeCharGroup(group) => input.chars().any(|ch| !group.contains(ch)),
    }
}