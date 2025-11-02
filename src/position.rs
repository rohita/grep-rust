use crate::pattern::{Pattern, PatternExpr};

#[derive(Debug, Clone)]
pub struct MatchPosition<'a> {
    pub(crate) expr: &'a PatternExpr,
    input: &'a [char],
    pub(crate) input_pos: usize,
    pub(crate) token_pos: usize,
}

impl<'a> MatchPosition<'a> {
    pub fn new(expr: &'a PatternExpr, input: &'a [char]) -> Self {
        Self {
            expr,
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
        &self.expr.tokens[self.token_pos]
    }

    /// Returns true if input is fully consumed.
    pub fn at_end_of_input(&self) -> bool {
        self.input_pos >= self.input.len()
    }

    /// Returns true if pattern is fully consumed.
    pub fn at_end_of_pattern(&self) -> bool {
        self.token_pos >= self.expr.tokens.len()
    }

    pub fn is_last_token(&self) -> bool {
        self.token_pos == self.expr.tokens.len() - 1
    }

    pub fn is_last_char(&self) -> bool {
        self.input_pos == self.input.len() - 1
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

    /// For quantifiers that may backtrack
    pub fn with_input_pos(&self, pos: usize) -> Self {
        Self { input_pos: pos, ..self.clone() }
    }

    pub fn with_token_pos(&self, pos: usize) -> Self {
        Self { token_pos: pos, ..self.clone() }
    }

    pub fn rewind_input(&self) -> Self {
        if self.input_pos == 0 {
            self.clone()
        } else {
            Self { input_pos: self.input_pos - 1, ..self.clone() }
        }
    }
}