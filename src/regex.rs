use crate::pattern;
use crate::pattern::Pattern;
use crate::position::MatchPosition;

pub fn match_pattern(input: &str, pattern: &str) -> bool {
    let expr = pattern::parse_pattern(pattern);
    let input_chars: Vec<char> = input.chars().collect();
    let start: MatchPosition = MatchPosition::new(&expr, &input_chars);

    // Start-anchored: must match from beginning only
    if expr.anchored_start {
        return match_from(&start);
    }

    // Otherwise: substring search — try every start position
    for start_pos in 0..input_chars.len() {
        if match_from(&start.with_input_pos(start_pos)) {
            return true;
        }
    }

    false
}

fn match_from(pos: &MatchPosition) -> bool {
    // If we consumed all pattern tokens
    if pos.at_end_of_pattern() {
        // Only succeed if either:
        // - we've also consumed the entire input, OR
        // - the pattern isn't anchored to the end.
        return !pos.expr.anchored_end || pos.at_end_of_input();
    }

    // If input exhausted but tokens remain
    if pos.at_end_of_input() {
        return false;
    }

    let token = pos.current_token();

    // If this is the last token and anchored_end is true
    if pos.expr.anchored_end
        && pos.is_last_token()
        && match_single(pos.current_char(), token)
    {
        return pos.is_last_char();
    }

    match token {
        Pattern::OneOrMore(inner) => match_one_or_more(pos, inner),
        Pattern::ZeroOrMore(inner) => match_zero_or_more(pos, inner),
        Pattern::ZeroOrOne(inner) => match_zero_or_one(pos, inner),

        // Base case: match one token and recurse
        _ => if match_single(pos.current_char(), token) {
            match_from(&pos.advance_both())
        } else {
            false
        }
    }
}

fn match_one_or_more(pos: &MatchPosition, inner: &Pattern) -> bool {
    // Must match at least one occurrence of `inner`
    if !pos.current_char2().is_some_and(|ch| match_single(ch, inner)) {
        return false;
    }

    // Consume first successful match
    let mut next_pos = pos.advance_input();

    // Greedily consume additional matches of the same pattern
    while next_pos.current_char2().is_some_and(|ch| match_single(ch, inner)) {
        next_pos = next_pos.advance_input();
    }

    // Now try backtracking: from most greedy length down to smallest length >= 1
    // Try to match the rest of the pattern from each backtrack point
    while next_pos.input_pos >= pos.input_pos + 1 {
        if match_from(&next_pos.with_token_pos(pos.token_pos + 1)) {
            return true;
        }

        next_pos = next_pos.with_input_pos(next_pos.input_pos - 1);
    }

    false
}

fn match_zero_or_one(pos: &MatchPosition, inner: &Pattern) -> bool {
    // Case 1: match one occurrence
    if pos.current_char2().is_some_and(|ch| match_single(ch, inner)) {
        // Continue matching from next char and next token
        if  match_from(&pos.advance_both()) {
            return true;
        }
    }

    // Case 2: skip this token entirely
    match_from(&pos.advance_token())
}

fn match_zero_or_more(pos: &MatchPosition, inner: &Pattern) -> bool {
    // Greedily consume as many `inner` matches as possible
    let mut next_pos = pos.clone();
    while next_pos.current_char2().is_some_and(|ch| match_single(ch, inner)) {
        next_pos = next_pos.advance_input();
    }

    // Backtrack: try decreasing number of repetitions
    // Try to match the rest of the pattern from each possible backtrack point
    while next_pos.input_pos >= pos.input_pos {
        if match_from(&next_pos.with_token_pos(pos.token_pos + 1)) {
            return true;
        }

        next_pos = next_pos.with_input_pos(next_pos.input_pos - 1);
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
