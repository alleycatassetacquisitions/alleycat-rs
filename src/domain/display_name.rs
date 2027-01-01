pub(crate) fn validate_display_name(name: &str) -> Result<&str, &'static str> {
    let name = name.trim();
    if !name.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
        return Err("Name must contain only printable ASCII characters (space through ~)");
    }
    if name.contains(['/', '(', ')', '"', '<', '>', '\\', '{', '}']) {
        return Err(r#"Name cannot contain / ( ) " < > \ { }"#);
    }
    if name.is_empty() || name.len() > 255 {
        return Err("Name must contain 1–255 characters after trimming whitespace");
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::validate_display_name;

    #[test]
    fn surrounding_whitespace_is_trimmed_before_validation() {
        let name = "\t\u{a0}  Corvid  Alliance \n";
        assert_eq!(validate_display_name(name).unwrap(), "Corvid  Alliance");
    }

    #[test]
    fn printable_ascii_is_allowed_except_for_forbidden_punctuation() {
        for character in ' '..='~' {
            let name = format!("A{character}B");
            let result = validate_display_name(&name);
            if r#"/()"<>\{}"#.contains(character) {
                assert!(result.is_err(), "{name:?}");
            } else {
                assert_eq!(result.unwrap(), name);
            }
        }
    }

    #[test]
    fn controls_and_non_ascii_characters_are_rejected() {
        for name in [
            "A\0B", "A\tB", "A\nB", "A\u{1f}B", "A\u{7f}B", "A\u{a0}B", "José", "🦾",
        ] {
            assert!(validate_display_name(name).is_err(), "{name:?}");
        }
    }

    #[test]
    fn length_is_checked_after_trimming() {
        let longest = "a".repeat(255);
        assert_eq!(
            validate_display_name(&format!(" {longest} ")).unwrap(),
            longest
        );
        for name in ["", " \t\n", &"a".repeat(256)] {
            assert!(validate_display_name(name).is_err());
        }
    }
}
