use crate::pattern::{Pattern};

#[derive(Debug, Clone)]
pub struct MatchPosition<'a> {
    tokens: &'a [Pattern],
    input: &'a [char],
    input_pos: usize,
    token_pos: usize,
}

impl<'a> MatchPosition<'a> {
    pub fn new(tokens: &'a [Pattern], input: &'a [char]) -> Self {
        Self {
            tokens,
            input,
            input_pos: 0,
            token_pos: 0,
        }
    }

    /// Returns the current input character, if any.
    pub fn current_char(&self) -> Option<char> {
        self.input.get(self.input_pos).copied()
    }

    /// Returns the current pattern token, if any.
    pub fn current_token(&self) -> &Pattern {
        &self.tokens[self.token_pos]
    }

    /// Returns true if current token is ^
    pub fn is_anchored_start(&self) -> bool {
        matches!(self.current_token(), Pattern::AnchoredStart)
    }

    /// Returns true if current token is $
    pub fn is_anchored_end(&self) -> bool {
        matches!(self.current_token(), Pattern::AnchoredEnd)
    }

    /// Returns true if input is fully consumed.
    pub fn at_end_of_input(&self) -> bool {
        self.input_pos >= self.input.len()
    }

    /// Returns true if pattern is fully consumed.
    pub fn at_end_of_pattern(&self) -> bool {
        self.token_pos >= self.tokens.len()
    }

    /// Advances input by one.
    pub fn advance_input(&self) -> Self {
        Self { input_pos: self.input_pos + 1, ..self.clone() }
    }

    /// Advances pattern by one.
    pub fn advance_token(&self) -> Self {
        Self { token_pos: self.token_pos + 1, ..self.clone() }
    }

    /// Advances both input and pattern by one.
    pub fn advance_both(&self) -> Self {
        Self {
            input_pos: self.input_pos + 1,
            token_pos: self.token_pos + 1,
            ..self.clone()
        }
    }

    pub fn with_input_pos(&self, pos: usize) -> Self {
        Self { input_pos: pos, ..self.clone() }
    }

    /// For quantifiers that may backtrack
    pub fn rewind_input(&self) -> Self {
        if self.input_pos == 0 {
            self.clone()
        } else {
            Self { input_pos: self.input_pos - 1, ..self.clone() }
        }
    }

    pub fn is_input_at(&self, pos: &MatchPosition) -> bool {
        self.input_pos == pos.input_pos
    }
}