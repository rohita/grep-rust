use std::iter::Peekable;
use std::str::Chars;
use crate::pattern::Pattern;
use crate::pattern::Pattern::Alternation;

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
        while let Some(ch) = self.chars.next() {
            let token = self.parse_single_token(ch);
            result.push(token);
        }
        result
    }

    fn parse_single_token(&mut self, ch: char) -> Pattern {
        let token = match ch {
            '\\' => self.parse_escape(),
            '[' => self.parse_char_group(),
            '(' => self.parse_alternation(),
            '.' => Pattern::AnyChar,
            other => Pattern::Literal(other),
        };
        self.parse_quantifier(token)
    }

    fn parse_alternation(&mut self) -> Pattern {
        let mut branches: Vec<Vec<Pattern>> = Vec::new();
        let mut current: Vec<Pattern> = Vec::new();
        while let Some(ch) = self.chars.next() {
            match ch {
                ')' => {
                    branches.push(current);
                    break;
                }
                '|' => {
                    branches.push(current);
                    current = Vec::new();
                }
                _ => {
                    let token = self.parse_single_token(ch);
                    current.push(token);
                }
            }
        }

        Alternation(branches)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let parser = Parser::new(r"^I see \d+ (cat|dog)s?$");
        let tokens = parser.parse();
        println!("{:?}", tokens);
    }
}


