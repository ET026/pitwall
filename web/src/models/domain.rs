//! Where the database meets `pitwall_domain`. Every conversion between a model or a column and a
//! domain type lives in this file, in both directions, so the domain never learns how it is stored
//! (ADR-003).
//!
//! Laravel only stores types that implement its column traits, and the domain implements none of
//! them. `web` can't add them either: Rust's orphan rule forbids implementing a foreign trait for a
//! foreign type. So each domain value is stored as a type of our own, or as plain text, with a
//! conversion each way.

use laravel::Enum;
use pitwall_domain::race_result::RaceKind;
use pitwall_domain::rules::Rule;
use serde::{Deserialize, Serialize};

/// A [`RaceKind`] in a text column. The names are in the database, so never rename a variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StoredRaceKind {
    Main,
    Sprint,
}

impl From<RaceKind> for StoredRaceKind {
    fn from(kind: RaceKind) -> Self {
        match kind {
            RaceKind::Main => Self::Main,
            RaceKind::Sprint => Self::Sprint,
        }
    }
}

impl From<StoredRaceKind> for RaceKind {
    fn from(kind: StoredRaceKind) -> Self {
        match kind {
            StoredRaceKind::Main => Self::Main,
            StoredRaceKind::Sprint => Self::Sprint,
        }
    }
}

/// Reads a rule from a text column. Store a rule with [`Rule::id`], which never changes.
pub fn parse_rule(id: &str) -> Result<Rule, UnknownRule> {
    Rule::from_id(id).ok_or_else(|| UnknownRule(id.to_owned()))
}

/// The database has a rule this version of Pitwall doesn't know, for example after a downgrade.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the database has rule {0:?}, which this version of Pitwall does not know")]
pub struct UnknownRule(pub String);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_race_kind_comes_back_as_it_was_stored() {
        for kind in [RaceKind::Main, RaceKind::Sprint] {
            assert_eq!(RaceKind::from(StoredRaceKind::from(kind)), kind);
        }
    }

    /// These are in databases we can't reach. If this test fails, change the code back.
    #[test]
    fn stored_race_kinds_never_change() {
        let names = [StoredRaceKind::Main, StoredRaceKind::Sprint]
            .map(|kind| serde_json::to_value(kind).expect("a race kind is plain text"));

        assert_eq!(names, ["main", "sprint"]);
    }

    #[test]
    fn every_rule_comes_back_as_it_was_stored() {
        for rule in Rule::ALL {
            assert_eq!(parse_rule(rule.id()), Ok(*rule));
        }
    }

    #[test]
    fn a_rule_from_a_newer_version_is_an_error() {
        assert_eq!(
            parse_rule("rule_from_the_future"),
            Err(UnknownRule("rule_from_the_future".to_owned()))
        );
    }
}
