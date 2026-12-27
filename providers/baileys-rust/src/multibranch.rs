//! Pure parsing primitives for the multibranch WhatsApp coordinator.
//! Routing is deliberately not activated until the coordinator and branch
//! runtimes have passed their integration and isolation tests.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Stable,
    Beta,
    Alpha,
    All,
    Default,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection<'a> {
    pub target: Target,
    pub command: &'a str,
}

/// Parse only a selector at the beginning of a message. Selectors are
/// case-insensitive; ordinary command text remains untouched when absent.
pub fn parse(input: &str) -> Option<Selection<'_>> {
    let trimmed = input.trim_start();
    let selectors = [
        ("S=/>", Target::Stable),
        ("B=/>", Target::Beta),
        ("A=/>", Target::Alpha),
        ("C=/>", Target::All),
        ("=/>", Target::Default),
    ];

    for (prefix, target) in selectors {
        if trimmed
            .get(..prefix.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(prefix))
        {
            let command = trimmed[prefix.len()..].trim_start();
            if command.is_empty() {
                return None;
            }
            return Some(Selection { target, command });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_explicit_and_default_selectors() {
        let cases = [
            ("S=/> ping", Target::Stable, "ping"),
            ("B=/> status", Target::Beta, "status"),
            ("A=/> menu", Target::Alpha, "menu"),
            ("C=/> hola", Target::All, "hola"),
            ("=/> status", Target::Default, "status"),
        ];
        for (input, target, command) in cases {
            assert_eq!(parse(input), Some(Selection { target, command }));
        }
    }

    #[test]
    fn selector_case_is_insensitive() {
        assert_eq!(parse("s=/> ping").unwrap().target, Target::Stable);
        assert_eq!(parse("b=/> ping").unwrap().target, Target::Beta);
        assert_eq!(parse("a=/> ping").unwrap().target, Target::Alpha);
        assert_eq!(parse("c=/> ping").unwrap().target, Target::All);
        assert_eq!(parse("=/ > ping"), None);
    }

    #[test]
    fn preserves_command_case_and_arguments() {
        assert_eq!(
            parse("B=/> Set Role User owner").unwrap().command,
            "Set Role User owner"
        );
    }

    #[test]
    fn ignores_missing_or_empty_selector_payloads() {
        assert_eq!(parse("status"), None);
        assert_eq!(parse("S=/>"), None);
        assert_eq!(parse("  C=/>   "), None);
        assert_eq!(parse("X=/> ping"), None);
    }

    #[test]
    fn default_selector_does_not_consume_explicit_selectors() {
        assert_eq!(parse("S=/> status").unwrap().target, Target::Stable);
        assert_eq!(parse("C=/> status").unwrap().target, Target::All);
    }
}
