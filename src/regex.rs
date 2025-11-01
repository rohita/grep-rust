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

    if let Pattern::OneOrMore(inner) = &tokens[token_pos] {
        return match_one_or_more(expr, input_chars, input_pos, token_pos, inner);
    }

    if let Pattern::ZeroOrOne(inner) = &tokens[token_pos] {
        return match_zero_or_one(expr, input_chars, input_pos, token_pos, inner);
    }

    // Standard recursive case
    if match_single(input_chars[input_pos], &tokens[token_pos]) {
        return match_from(expr, input_chars, input_pos + 1, token_pos + 1);
    }

    false
}

fn match_one_or_more(
    expr: &PatternExpr,
    input_chars: &[char],
    input_pos: usize,
    token_pos: usize,
    inner: &Pattern
) -> bool {
    let mut pos = input_pos;
    let len = input_chars.len();

    // Must match at least once
    if pos < len && match_single(input_chars[pos], inner) {
        pos += 1;
    } else {
        return false;
    }

    // Greedily match additional repeats
    while pos < len && match_single(input_chars[pos], inner) {
        pos += 1;
    }

    // Now try backtracking:
    // from most greedy length down to smallest length >= 1
    while pos >= input_pos + 1 {
        if match_from(expr, input_chars, pos, token_pos + 1) {
            return true;
        }
        pos -= 1;
    }

    false
}

fn match_zero_or_one(
    expr: &PatternExpr,
    input_chars: &[char],
    input_pos: usize,
    token_pos: usize,
    inner: &Pattern,
) -> bool {
    // Case 1: match one occurrence
    if input_pos < input_chars.len() && match_single(input_chars[input_pos], inner) {
        // Continue matching from next char and next token
        if match_from(expr, input_chars, input_pos + 1, token_pos + 1) {
            return true;
        }
    }

    // Case 2: skip this token entirely
    match_from(expr, input_chars, input_pos, token_pos + 1)
}


fn match_single(ch: char, pat: &Pattern) -> bool {
    match pat {
        Pattern::Literal(c) => ch == *c,
        Pattern::AnyDigit => ch.is_ascii_digit(),
        Pattern::AnyWord => ch.is_ascii_alphanumeric() || ch == '_',
        Pattern::PositiveCharGroup(group) => group.contains(ch),
        Pattern::NegativeCharGroup(group) => !group.contains(ch),
        Pattern::OneOrMore(_) => {
            // Not valid for single-char match — must be handled in match_from
            panic!("match_single called on a OneOrMore quantifier pattern")
        },
        Pattern::ZeroOrOne(_) => {
            panic!("match_single called on a ZeroOrOne quantifier pattern")
        },
        Pattern::ZeroOrMore(_) => {
            panic!("match_single called on a ZeroOrMore quantifier pattern")
        }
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
