use std::iter::Peekable;
use std::str::Chars;
use crate::pattern::Pattern;

pub struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(raw: &'a str) -> Self {
        Self { chars: raw.chars().peekable() }
    }

    pub fn parse(mut self) -> Vec<Pattern> {
        let mut tokens = Vec::new();

        // Check beginning anchor (must be literally first char)
        if matches!(self.chars.peek(), Some('^')) {
            tokens.push(Pattern::AnchoredStart);
            self.chars.next();
        }

        // Parse main body
        tokens.extend(self.parse_sequence());

        // Check end anchor (must be literally last token)
        if let Some(Pattern::Literal('$')) = tokens.last() {
            tokens.pop();
            tokens.push(Pattern::AnchoredEnd);
        }

        tokens
    }

    /// Main token parser, returns Vec<Pattern>
    pub fn parse_sequence(&mut self) -> Vec<Pattern> {
        let mut result = Vec::new();

        while let Some(c) = self.chars.next() {
            let token = match c {
                '\\' => self.parse_escape(),
                '['  => self.parse_char_group(),
                '.'  => Pattern::AnyChar,
                other => Pattern::Literal(other),
            };

            let token = self.parse_quantifier(token);
            result.push(token);
        }

        result
    }

    fn parse_escape(&mut self) -> Pattern {
        match self.chars.next() {
            Some('d') => Pattern::AnyDigit,
            Some('w') => Pattern::AnyWord,
            Some(other) => Pattern::Literal(other),
            None => Pattern::Literal('\\'),
        }
    }

    fn parse_char_group(&mut self) -> Pattern {
        let mut neg = false;
        if let Some('^') = self.chars.peek() {
            neg = true;
            self.chars.next();
        }

        let mut group = String::new();
        while let Some(ch) = self.chars.next() {
            if ch == ']' { break; }
            group.push(ch);
        }

        if neg {
            Pattern::NegativeCharGroup(group)
        } else {
            Pattern::PositiveCharGroup(group)
        }
    }

    fn parse_quantifier(&mut self, token: Pattern) -> Pattern {
        match self.chars.peek() {
            Some('+') => { self.chars.next(); Pattern::OneOrMore(Box::new(token)) }
            Some('*') => { self.chars.next(); Pattern::ZeroOrMore(Box::new(token)) }
            Some('?') => { self.chars.next(); Pattern::ZeroOrOne(Box::new(token)) }
            _ => token,
        }
    }
}


