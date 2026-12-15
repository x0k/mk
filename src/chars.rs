pub fn is_new_line(&(_, c): &(usize, char)) -> bool {
    c == '\n'
}

pub fn find_new_line_index(content: &str) -> Option<usize> {
    content.char_indices().find(is_new_line).map(|(i, _)| i)
}

pub fn is_not_indentation(&(_, c): &(usize, char)) -> bool {
    !c.is_whitespace() || c == '\n'
}

pub fn find_not_indentation(content: &str) -> Option<(usize, char)> {
    content.char_indices().find(is_not_indentation)
}

pub fn contains_glob_pattern_symbols(content: &str) -> bool {
    // `-` is deliberately not a glob symbol here: it is a valid segment
    // name char, and counting it would misdetect plain names as patterns.
    content
        .chars()
        .any(|c| matches!(c, '*' | '!' | '?' | '[' | ']'))
}

pub fn is_valid_segment_name_char(char: char) -> bool {
    char.is_alphanumeric() || matches!(char, '/' | '_' | '-' | '.' | '*' | '!' | '?' | '[' | ']')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_find_new_line() {
        assert_eq!(find_new_line_index("\ncontent"), Some(0));
    }
}
