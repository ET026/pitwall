//! The catalog of scoring rules. A rule judges a prediction against a result and returns hits.
//! It knows nothing about points (ADR-001).
//!
//! To add a rule: add a line to `catalog!`, write its module, and let the compiler point out the
//! rest. A rule that needs a new guess also needs a new optional field in `Prediction`.

mod correct_winner;
mod fastest_in_qualifying;
mod fastest_lap;
mod top_three_exact;
mod top_three_wrong_position;

use crate::driver::DriverId;
use crate::prediction::Prediction;
use crate::race_result::{RaceKind, RaceResult};

/// Declares every rule in one place, so a rule can't be missing from [`Rule::ALL`] and can't be
/// without an identifier.
macro_rules! catalog {
    ($($(#[$doc:meta])* $rule:ident => $id:literal,)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Rule {
            $($(#[$doc])* $rule,)+
        }

        impl Rule {
            /// Every rule Pitwall has, in the order players see them.
            pub const ALL: &[Rule] = &[$(Rule::$rule,)+];

            /// The name of this rule outside the code, such as in the database. Never change it:
            /// leagues and scores that were stored before would lose their rule.
            pub const fn id(self) -> &'static str {
                match self {
                    $(Rule::$rule => $id,)+
                }
            }
        }
    };
}

catalog! {
    /// The predicted winner won.
    CorrectWinner => "correct_winner",
    /// A predicted driver finished in exactly that position. Up to three hits.
    TopThreeExact => "top_three_exact",
    /// A predicted driver finished in the top three, but in another position. Up to three hits.
    TopThreeWrongPosition => "top_three_wrong_position",
    /// The predicted driver was fastest in qualifying, whatever their place on the grid.
    FastestInQualifying => "fastest_in_qualifying",
    /// The predicted driver set the fastest lap of the race.
    FastestLap => "fastest_lap",
}

/// One guess that was right. Together with the rule this is enough to explain a score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub driver: DriverId,
}

impl Rule {
    /// `None` if no rule has this identifier, for example after going back to an older version.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|rule| rule.id() == id)
    }

    /// For a sprint a player only predicts the top three (ADR-004).
    pub const fn applies_to(self, kind: RaceKind) -> bool {
        match (kind, self) {
            (RaceKind::Main, _) => true,
            (
                RaceKind::Sprint,
                Self::CorrectWinner | Self::TopThreeExact | Self::TopThreeWrongPosition,
            ) => true,
            (RaceKind::Sprint, Self::FastestInQualifying | Self::FastestLap) => false,
        }
    }

    /// Which guesses were right, according to this rule.
    pub fn evaluate(self, prediction: &Prediction, result: &RaceResult) -> Vec<Hit> {
        match self {
            Self::CorrectWinner => correct_winner::evaluate(prediction, result),
            Self::TopThreeExact => top_three_exact::evaluate(prediction, result),
            Self::TopThreeWrongPosition => top_three_wrong_position::evaluate(prediction, result),
            Self::FastestInQualifying => fastest_in_qualifying::evaluate(prediction, result),
            Self::FastestLap => fastest_lap::evaluate(prediction, result),
        }
    }
}

/// A hit if the guess is right. An empty guess and an unknown answer never match each other.
fn hit_if_same(guess: Option<DriverId>, actual: Option<DriverId>) -> Vec<Hit> {
    match (guess, actual) {
        (Some(guess), Some(actual)) if guess == actual => vec![Hit { driver: guess }],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// These are stored in databases we can't reach. If this test fails, change the code back.
    #[test]
    fn identifiers_never_change() {
        let ids: Vec<_> = Rule::ALL.iter().map(|rule| rule.id()).collect();

        assert_eq!(
            ids,
            [
                "correct_winner",
                "top_three_exact",
                "top_three_wrong_position",
                "fastest_in_qualifying",
                "fastest_lap"
            ]
        );
    }

    #[test]
    fn every_rule_can_be_found_by_its_identifier() {
        for rule in Rule::ALL {
            assert_eq!(Rule::from_id(rule.id()), Some(*rule));
        }
        assert_eq!(Rule::from_id("no_such_rule"), None);
    }
}
