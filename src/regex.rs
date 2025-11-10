use crate::parser::Parser;
use crate::pattern::Pattern;
use crate::position::MatchPosition;

pub fn match_pattern(input: &str, pattern: &str) -> bool {
    let parser = Parser::new(pattern);
    let tokens = parser.parse();
    let input_chars: Vec<char> = input.chars().collect();
    let start: MatchPosition = MatchPosition::new(&tokens, &input_chars);

    // Start-anchored: must match from beginning only
    if matches!(tokens.first(), Some(Pattern::AnchoredStart)) {
        // Skip anchor token, match from pattern[1] and input[0]
        return match_from(&start.advance_token());
    }

    // Otherwise: substring search — try every start position
    for start_pos in 0..=input_chars.len() {
        if match_from(&start.with_input_pos(start_pos)) {
            return true;
        }
    }

    false
}

fn match_from(pos: &MatchPosition) -> bool {
    // If we consumed all pattern tokens
    if pos.at_end_of_pattern() {
        return true; // success: nothing left to match
    }

    let token = pos.current_token();

    match token {
        // AnchoredEnd enforces that we must be at the end of input
        Pattern::AnchoredEnd => {
            return pos.at_end_of_input();
        }

        Pattern::Alternation(branches) => {
            // Try each branch
            for branch in branches {
                println!("In branch {:?}", branch);
                let mut branch_pos = pos.clone();
                let mut matched = true;
                for token in branch {
                    if !match_token(&branch_pos, token) {
                        matched = false;
                        break;
                    }
                    branch_pos = branch_pos.advance_input();
                }

                if matched {
                    println!("MATCHED {:?}", branch);
                    if match_from(&branch_pos.advance_token()) {
                        return true;
                    }
                }
            }

            false
        }

        // For all other tokens:
        _ => {
            // Try to match current token
            if match_token(pos, token) {
                return match token.is_qualifier() {
                    true => true, // Qualifiers perform their own advancement
                    false => match_from(&pos.advance_both()), // Regular token: advance token + input
                };
            }

            false
        }
    }
}

fn match_one_or_more(pos: &MatchPosition, inner: &Pattern) -> bool {
    // Must match at least one occurrence of `inner`
    if !match_token(pos, inner) {
        return false;
    }
    match_zero_or_more(&pos.advance_input(), inner)
}

fn match_zero_or_one(pos: &MatchPosition, inner: &Pattern) -> bool {
    // Case 1: match one occurrence
    if match_token(pos, inner) {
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
    while match_token(&next_pos, inner) {
        next_pos = next_pos.advance_input();
    }

    // Now, after consuming as many as possible, we need to check if
    // the rest of the pattern matches from this position.
    // This is the backtracking step.
    let mut backtrack_pos = next_pos;
    loop {
        if match_from(&backtrack_pos.advance_token()) {
            return true;
        }

        // Keep trying shorter matches until we reach the starting position
        if backtrack_pos.input_pos == pos.input_pos {
            break;
        }

        // Move one step backward to try shorter match
        backtrack_pos = backtrack_pos.rewind_input();
    }

    false
}


fn match_token(pos: &MatchPosition, pat: &Pattern) -> bool {
    // Handle tokens that do not need to inspect the current char first,
    // or that delegate to their own handlers.
    match pat {
        Pattern::AnchoredStart | Pattern::AnchoredEnd => return false, // handled at top-level
        Pattern::OneOrMore(inner) => return match_one_or_more(pos, inner),
        Pattern::ZeroOrOne(inner) => return match_zero_or_one(pos, inner),
        Pattern::ZeroOrMore(inner) => return match_zero_or_more(pos, inner),
        Pattern::Alternation(_) => return false, // handled in match_from
        _ => {} // fallthrough to char-based matching
    }

    // Now we handle tokens that require a current input character.
    let ch = match pos.current_char() {
        Some(ch) => ch,
        None => return false,
    };

    match pat {
        Pattern::Literal(c) => ch == *c,
        Pattern::AnyDigit => ch.is_ascii_digit(),
        Pattern::AnyWord => ch.is_ascii_alphanumeric() || ch == '_',
        Pattern::AnyChar => true,
        Pattern::PositiveCharGroup(group) => group.contains(ch),
        Pattern::NegativeCharGroup(group) => !group.contains(ch),

        // We already handled qualifiers and anchors above; other arms are unreachable here
        _ => false,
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
        assert!(match_pattern("dog", r"dogs?$"));

        assert!(match_pattern("a cat", r"a (cat|dog)"));
        assert!(!match_pattern("a cog", r"a (cat|dog)"));
        assert!(match_pattern("I see 1 cat", r"^I see \d+ (cat|dog)s?$"));
        assert!(!match_pattern("I see 2 dog3", r"^I see \d+ (cat|dog)s?$"));
    }
}

