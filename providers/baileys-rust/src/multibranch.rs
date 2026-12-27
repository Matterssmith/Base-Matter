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

/// A concrete runtime branch. Ordering is stable and intentional for fan-out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Stable,
    Beta,
    Alpha,
}

impl Branch {
    pub const ALL: [Self; 3] = [Self::Stable, Self::Beta, Self::Alpha];

    pub const fn marker(self) -> &'static str {
        match self {
            Self::Stable => "",
            Self::Beta => "〔B〕",
            Self::Alpha => "〔A〕",
        }
    }
}

/// All runtimes start disabled. Stable is the initial default, not an enabled runtime.
/// Persistence and owner-authorized chat commands belong to the integration layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchPolicy {
    default_branch: Branch,
    enabled: [bool; 3],
}

impl Default for BranchPolicy {
    fn default() -> Self {
        Self {
            default_branch: Branch::Stable,
            enabled: [false; 3],
        }
    }
}

impl BranchPolicy {
    pub const fn default_branch(&self) -> Branch {
        self.default_branch
    }

    pub fn set_default_branch(&mut self, branch: Branch) {
        self.default_branch = branch;
    }

    pub fn set_enabled(&mut self, branch: Branch, enabled: bool) {
        self.enabled[Self::index(branch)] = enabled;
    }

    pub fn is_enabled(&self, branch: Branch) -> bool {
        self.enabled[Self::index(branch)]
    }

    /// Resolve selectors to enabled runtimes only. All uses Stable/Beta/Alpha order.
    pub fn resolve(&self, target: Target) -> Vec<Branch> {
        let candidates: &[Branch] = match target {
            Target::Stable => &[Branch::Stable],
            Target::Beta => &[Branch::Beta],
            Target::Alpha => &[Branch::Alpha],
            Target::All => &Branch::ALL,
            Target::Default => match self.default_branch {
                Branch::Stable => &[Branch::Stable],
                Branch::Beta => &[Branch::Beta],
                Branch::Alpha => &[Branch::Alpha],
            },
        };
        candidates
            .iter()
            .copied()
            .filter(|branch| self.is_enabled(*branch))
            .collect()
    }

    const fn index(branch: Branch) -> usize {
        match branch {
            Branch::Stable => 0,
            Branch::Beta => 1,
            Branch::Alpha => 2,
        }
    }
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
    #[test]
    fn policy_starts_with_every_runtime_disabled_and_stable_default() {
        let policy = BranchPolicy::default();
        assert_eq!(policy.default_branch(), Branch::Stable);
        assert!(Branch::ALL.iter().all(|branch| !policy.is_enabled(*branch)));
        assert!(policy.resolve(Target::Default).is_empty());
        assert!(policy.resolve(Target::All).is_empty());
    }

    #[test]
    fn default_branch_can_be_changed_independently_of_enabled_runtimes() {
        let mut policy = BranchPolicy::default();
        policy.set_enabled(Branch::Beta, true);
        policy.set_default_branch(Branch::Beta);
        assert_eq!(policy.resolve(Target::Default), vec![Branch::Beta]);
        policy.set_default_branch(Branch::Alpha);
        assert!(policy.resolve(Target::Default).is_empty());
        policy.set_enabled(Branch::Alpha, true);
        assert_eq!(policy.resolve(Target::Default), vec![Branch::Alpha]);
    }

    #[test]
    fn all_selector_fans_out_only_to_enabled_runtimes_in_fixed_order() {
        let mut policy = BranchPolicy::default();
        policy.set_enabled(Branch::Alpha, true);
        policy.set_enabled(Branch::Stable, true);
        assert_eq!(
            policy.resolve(Target::All),
            vec![Branch::Stable, Branch::Alpha]
        );
        policy.set_enabled(Branch::Beta, true);
        assert_eq!(
            policy.resolve(Target::All),
            vec![Branch::Stable, Branch::Beta, Branch::Alpha]
        );
    }

    #[test]
    fn branch_response_markers_match_the_selector_contract() {
        assert_eq!(Branch::Stable.marker(), "");
        assert_eq!(Branch::Beta.marker(), "〔B〕");
        assert_eq!(Branch::Alpha.marker(), "〔A〕");
    }
}
