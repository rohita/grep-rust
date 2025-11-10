#[derive(Debug, PartialEq)]
pub enum Pattern {
    AnchoredStart,              // ^..
    AnchoredEnd,                // ..$
    Literal(char),
    AnyDigit,                   // \d
    AnyWord,                    // \w
    AnyChar,                    // .
    PositiveCharGroup(String),  // [..]
    NegativeCharGroup(String),  // [^..]
    OneOrMore(Box<Pattern>),    // +
    ZeroOrMore(Box<Pattern>),   // *
    ZeroOrOne(Box<Pattern>),    // ?
    Alternation(Vec<Vec<Pattern>>),  // (a|b|c)
}

impl Pattern {
    pub fn is_qualifier(&self) -> bool {
        match self {
            Pattern::OneOrMore(_) | Pattern::ZeroOrMore(_) | Pattern::ZeroOrOne(_) | Pattern::Alternation(_) => true,
            _ => false,
        }
    }
}
