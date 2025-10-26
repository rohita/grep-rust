use crate::pattern;
use crate::pattern::Pattern;

pub fn match_pattern(input: &str, pattern: &str) -> bool {
    let expr = pattern::parse_pattern(pattern);
    let input_chars: Vec<char> = input.chars().collect();
    let tokens = &expr.tokens;

    if expr.anchored_start {
        // Must match at start only
        return match_from(&input_chars, tokens, 0, 0);
    }

    // Try each start position (sliding tape)
    for start_pos in 0..input_chars.len() {
        if match_from(&input_chars, &tokens, start_pos, 0) {
            return true;
        }
    }

    false
}

fn match_from(
    input: &[char],
    tokens: &[Pattern],
    input_pos: usize,
    token_pos: usize,
) -> bool {
    // If we consumed the whole pattern, it's a match (substring semantics).
    if token_pos == tokens.len() {
        return true;
    }

    // If input exhausted but pattern remains, this path fails.
    if input_pos >= input.len() {
        return false;
    }

    if match_single(input[input_pos], &tokens[token_pos]) {
        // advance both
        return match_from(input, tokens, input_pos + 1, token_pos + 1);
    }

    // current char doesn't match current pattern token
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
