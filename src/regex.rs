use crate::pattern;
use crate::pattern::{Pattern, PatternExpr};


pub fn match_pattern(input: &str, pattern: &str) -> bool {
    let expr = pattern::parse_pattern(pattern);
    let input_chars: Vec<char> = input.chars().collect();

    // Start-anchored: must match from beginning only
    if expr.anchored_start {
        return match_from(&expr, &input_chars, 0, 0);
    }

    // Otherwise: substring search — try every start position
    for start_pos in 0..input_chars.len() {
        if match_from(&expr, &input_chars, start_pos, 0) {
            return true;
        }
    }

    false
}

fn match_from(
    expr: &PatternExpr,
    input_chars: &[char],
    input_pos: usize,
    token_pos: usize,
) -> bool {
    let tokens = &expr.tokens;

    // If we consumed all pattern tokens
    if token_pos == tokens.len() {
        // If anchored-end: only succeed if input is also fully consumed
        return !expr.anchored_end || input_pos == input_chars.len();
    }

    // If input exhausted but tokens remain
    if input_pos >= input_chars.len() {
        return false;
    }

    // If this is the last token and anchored_end is true
    if expr.anchored_end
        && token_pos == tokens.len() - 1
        && match_single(input_chars[input_pos], &tokens[token_pos])
    {
        return input_pos == input_chars.len() - 1;
    }

    // Standard recursive case
    if match_single(input_chars[input_pos], &tokens[token_pos]) {
        return match_from(expr, input_chars, input_pos + 1, token_pos + 1);
    }

    false
}

fn match_single(ch: char, pat: &Pattern) -> bool {
    match pat {
        Pattern::Literal(c) => ch == *c,
        Pattern::AnyDigit => ch.is_ascii_digit(),
        Pattern::AnyWord => ch.is_ascii_alphanumeric() || ch == '_',
        Pattern::PositiveCharGroup(group) => group.contains(ch),
        Pattern::NegativeCharGroup(group) => !group.contains(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        assert!(match_pattern("bat", "b"));
        assert!(match_pattern("3apple", r"\dapple"));
        assert!(match_pattern("abc_0_xyz", r"\d"));
        assert!(match_pattern("cat", "[c]at"));
        assert!(!match_pattern("bat", "[c]at"));
        assert!(match_pattern("dog", r"[^abc]"));
        assert!(match_pattern("sally has 124 apples", r"\d\d\d apples"));
        assert!(!match_pattern("sally has 124 apples", r"\d\\d\d apples"));
    }
}
