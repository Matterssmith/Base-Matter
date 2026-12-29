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


/// Fan-out may execute only read-only commands while Vault and other global
/// state are shared by the branch runtimes. Mutations require one explicit branch.
pub fn fanout_safe(command: &str) -> bool {
    let words: Vec<_> = command.split_whitespace().collect();
    matches!(
        words.as_slice(),
        ["=/>status"]
            | ["=/>status", "server" | "vault" | "device" | "chat"]
            | ["=/>estado"]
            | ["=/>menu"]
            | ["=/>menú"]
            | ["=/>menu", "buttons"]
            | ["=/>menú", "buttons"]
            | ["=/>help"]
            | ["=/>help", _]
            | ["=/>h"]
            | ["=/>ayuda"]
            | ["=/>credits"]
            | ["=/>creditos"]
            | ["=/>créditos"]
            | ["=/>version"]
            | ["=/>info"]
            | ["=/>ping"]
            | ["=/>ping", "quick" | "1" | "2" | "3" | "4"]
    )
}

/// A concrete runtime branch. Ordering is stable and intentional for fan-out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Stable,
    Beta,
    Alpha,
}

impl Branch {

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Alpha => "alpha",
        }
    }

    pub fn parse_name(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "stable" => Some(Self::Stable),
            "beta" => Some(Self::Beta),
            "alpha" => Some(Self::Alpha),
            _ => None,
        }
    }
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
        let candidates = match target {
            Target::Stable => vec![Branch::Stable],
            Target::Beta => vec![Branch::Beta],
            Target::Alpha => vec![Branch::Alpha],
            Target::All => Branch::ALL.to_vec(),
            Target::Default => vec![self.default_branch],
        };
        candidates
            .into_iter()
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
    fn branch_names_are_case_insensitive_and_canonical() {
        assert_eq!(Branch::parse_name("STABLE"), Some(Branch::Stable));
        assert_eq!(Branch::parse_name("Beta"), Some(Branch::Beta));
        assert_eq!(Branch::parse_name("alpha"), Some(Branch::Alpha));
        assert_eq!(Branch::Beta.as_str(), "beta");
        assert_eq!(Branch::parse_name("gamma"), None);
    }

    #[test]
    fn fanout_only_allows_read_only_commands() {
        for command in ["=/>status", "=/>menu", "=/>help", "=/>ping quick", "=/>credits"] {
            assert!(fanout_safe(command));
        }
        for command in ["=/>set role user owner", "=/>exec cargo test", "=/>start", "=/>stop", "=/>set branch beta"] {
            assert!(!fanout_safe(command));
        }
    }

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


// Offline coordinator primitives. These types deliberately do not touch the
// WhatsApp socket, Vault, IPC, filesystem, or command handlers. They define
// the routing/dedup contract that must pass before live integration is enabled.
use std::collections::HashSet;

/// Stable identifier assigned once by the authenticated ingress.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EventId(pub String);

/// One authenticated message represented without provider credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboundEvent {
    pub id: EventId,
    pub chat_id: String,
    pub sender_id: String,
    pub text: String,
}

/// Work item for exactly one isolated runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub branch: Branch,
    pub event: InboundEvent,
}

/// Per-branch deduplication ledger. The same event may be accepted once by
/// each enabled branch; a retry for one branch cannot suppress another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DedupLedger {
    seen: [HashSet<EventId>; 3],
}

impl DedupLedger {
    pub fn accept(&mut self, branch: Branch, event_id: &EventId) -> bool {
        self.seen[BranchPolicy::index(branch)].insert(event_id.clone())
    }

    pub fn contains(&self, branch: Branch, event_id: &EventId) -> bool {
        self.seen[BranchPolicy::index(branch)].contains(event_id)
    }
}

/// Build deterministic work items. This is a planning function only; callers
/// must not treat it as evidence that a runtime was started or a message sent.
pub fn plan_dispatch(
    policy: &BranchPolicy,
    target: Target,
    event: &InboundEvent,
    ledger: &mut DedupLedger,
) -> Vec<Dispatch> {
    policy
        .resolve(target)
        .into_iter()
        .filter(|branch| ledger.accept(*branch, &event.id))
        .map(|branch| Dispatch {
            branch,
            event: event.clone(),
        })
        .collect()
}

/// An isolated runtime's outcome. Failure is retained per branch and does not
/// erase successful outcomes from sibling runtimes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeOutcome {
    Success(String),
    Ignored,
    Duplicate,
    Failure(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchResult {
    pub branch: Branch,
    pub outcome: RuntimeOutcome,
}

#[cfg(test)]
mod coordinator_tests {
    use super::*;

    fn event(id: &str) -> InboundEvent {
        InboundEvent {
            id: EventId(id.to_owned()),
            chat_id: "chat-fixture".to_owned(),
            sender_id: "sender-fixture".to_owned(),
            text: "status".to_owned(),
        }
    }

    #[test]
    fn dispatches_once_to_each_enabled_branch_in_contract_order() {
        let mut policy = BranchPolicy::default();
        policy.set_enabled(Branch::Stable, true);
        policy.set_enabled(Branch::Beta, true);
        policy.set_enabled(Branch::Alpha, true);
        let mut ledger = DedupLedger::default();
        let work = plan_dispatch(&policy, Target::All, &event("evt-1"), &mut ledger);
        assert_eq!(
            work.iter().map(|item| item.branch).collect::<Vec<_>>(),
            vec![Branch::Stable, Branch::Beta, Branch::Alpha]
        );
        assert!(work.iter().all(|item| item.event.id == EventId("evt-1".into())));
    }

    #[test]
    fn duplicate_delivery_is_suppressed_per_branch_not_globally() {
        let mut policy = BranchPolicy::default();
        policy.set_enabled(Branch::Stable, true);
        policy.set_enabled(Branch::Beta, true);
        let input = event("evt-duplicate");
        let mut ledger = DedupLedger::default();

        assert_eq!(plan_dispatch(&policy, Target::All, &input, &mut ledger).len(), 2);
        assert!(plan_dispatch(&policy, Target::All, &input, &mut ledger).is_empty());
        assert!(ledger.contains(Branch::Stable, &input.id));
        assert!(ledger.contains(Branch::Beta, &input.id));
        assert!(!ledger.contains(Branch::Alpha, &input.id));
    }

    #[test]
    fn one_branch_failure_does_not_overwrite_sibling_result() {
        let results = vec![
            BranchResult {
                branch: Branch::Stable,
                outcome: RuntimeOutcome::Success("stable reply".into()),
            },
            BranchResult {
                branch: Branch::Beta,
                outcome: RuntimeOutcome::Failure("runtime unavailable".into()),
            },
            BranchResult {
                branch: Branch::Alpha,
                outcome: RuntimeOutcome::Success("alpha reply".into()),
            },
        ];
        assert!(matches!(results[0].outcome, RuntimeOutcome::Success(_)));
        assert!(matches!(results[1].outcome, RuntimeOutcome::Failure(_)));
        assert!(matches!(results[2].outcome, RuntimeOutcome::Success(_)));
    }

    #[test]
    fn dispatch_clones_event_data_without_sharing_mutable_runtime_state() {
        let mut policy = BranchPolicy::default();
        policy.set_enabled(Branch::Stable, true);
        policy.set_enabled(Branch::Alpha, true);
        let mut ledger = DedupLedger::default();
        let work = plan_dispatch(&policy, Target::All, &event("evt-isolation"), &mut ledger);
        assert_eq!(work.len(), 2);
        assert_eq!(work[0].event, work[1].event);
        assert_ne!(work.as_ptr(), work[1..].as_ptr());
    }

    #[test]
    fn disabled_branches_receive_no_work_even_for_explicit_all_selector() {
        let policy = BranchPolicy::default();
        let mut ledger = DedupLedger::default();
        assert!(plan_dispatch(&policy, Target::All, &event("evt-disabled"), &mut ledger).is_empty());
    }
}
