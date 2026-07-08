pub fn is_doc_start(line: &str) -> bool {
    line.starts_with("doc ")
}

pub fn parse_doc_type(line: &str) -> Option<String> {
    let rest = line.strip_prefix("doc ")?.trim();
    let rest = rest.strip_suffix('{')?.trim();

    if rest.is_empty() {
        None
    } else {
        Some(rest.to_string())
    }
}

pub fn split_key_value(s: &str) -> Option<(&str, &str)> {
    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;

    for (i, c) in s.char_indices() {
        if escape {
            escape = false;
            continue;
        }

        if c == '\\' {
            escape = true;
            continue;
        }

        if c == '"' && !in_single {
            in_double = !in_double;
            continue;
        }

        if c == '\'' && !in_double {
            in_single = !in_single;
            continue;
        }

        if c == '=' && !in_single && !in_double {
            let left = &s[..i];
            let right = &s[i + c.len_utf8()..];
            return Some((left, right));
        }
    }

    None
}

pub fn strip_inline_comment(s: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;

    let mut iter = s.char_indices().peekable();

    while let Some((idx, c)) = iter.next() {
        if escape {
            escape = false;
            continue;
        }

        if c == '\\' {
            escape = true;
            continue;
        }

        if c == '"' && !in_single {
            in_double = !in_double;
            continue;
        }

        if c == '\'' && !in_double {
            in_single = !in_single;
            continue;
        }

        if !in_single && !in_double {
            if c == '#' {
                return s[..idx].trim();
            }

            if c == '/' {
                if let Some((_, next)) = iter.peek() {
                    if *next == '/' {
                        return s[..idx].trim();
                    }
                }
            }
        }
    }

    s.trim()
}

pub fn split_outside_string(s: &str, sep: char) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0;

    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;

    for (i, c) in s.char_indices() {
        if escape {
            escape = false;
            continue;
        }

        if c == '\\' {
            escape = true;
            continue;
        }

        if c == '"' && !in_single {
            in_double = !in_double;
            continue;
        }

        if c == '\'' && !in_double {
            in_single = !in_single;
            continue;
        }

        if c == sep && !in_single && !in_double {
            result.push(&s[start..i]);
            start = i + c.len_utf8();
        }
    }

    result.push(&s[start..]);
    result
}

pub fn strip_wrapped_string(s: &str, quote: char) -> Option<&str> {
    let s = s.trim();

    if !s.starts_with(quote) || !s.ends_with(quote) || s.len() < 2 {
        return None;
    }

    Some(&s[quote.len_utf8()..s.len() - quote.len_utf8()])
}

pub fn unescape_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('t') => result.push('\t'),
                Some('r') => result.push('\r'),
                Some('"') => result.push('"'),
                Some('\'') => result.push('\''),
                Some('\\') => result.push('\\'),
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }

    result
}
