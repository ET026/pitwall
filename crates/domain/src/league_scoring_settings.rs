//! What one league chose: which rules are on and how many points one hit is worth (ADR-001).

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::race_result::RaceKind;
use crate::rules::Rule;

/// The prices of one league. A rule without a price is off, so a new rule in Pitwall never changes
/// the scores of a league that already exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeagueScoringSettings {
    prices: BTreeMap<(RaceKind, Rule), i32>,
}

impl LeagueScoringSettings {
    /// A league where every rule is off.
    pub const fn all_off() -> Self {
        Self {
            prices: BTreeMap::new(),
        }
    }

    /// Turns a rule on, or changes its price. One hit can also cost points or be worth nothing.
    pub fn enable(
        &mut self,
        kind: RaceKind,
        rule: Rule,
        points_per_hit: i32,
    ) -> Result<(), RuleDoesNotApply> {
        if !rule.applies_to(kind) {
            return Err(RuleDoesNotApply { kind, rule });
        }
        self.prices.insert((kind, rule), points_per_hit);
        Ok(())
    }

    pub fn disable(&mut self, kind: RaceKind, rule: Rule) {
        self.prices.remove(&(kind, rule));
    }

    /// The rules that are on for this kind of race, with the points for one hit, in the order of
    /// the catalog.
    pub fn enabled(&self, kind: RaceKind) -> impl Iterator<Item = (Rule, i32)> {
        self.prices
            .iter()
            .filter(move |((of, _), _)| *of == kind)
            .map(|((_, rule), points)| (*rule, *points))
    }
}

/// What a new league starts with. A sprint is worth about half.
impl Default for LeagueScoringSettings {
    fn default() -> Self {
        Self {
            prices: BTreeMap::from([
                ((RaceKind::Main, Rule::CorrectWinner), 10),
                ((RaceKind::Main, Rule::TopThreeExact), 5),
                ((RaceKind::Main, Rule::TopThreeWrongPosition), 2),
                ((RaceKind::Main, Rule::FastestInQualifying), 5),
                ((RaceKind::Main, Rule::FastestLap), 5),
                ((RaceKind::Sprint, Rule::CorrectWinner), 5),
                ((RaceKind::Sprint, Rule::TopThreeExact), 3),
                ((RaceKind::Sprint, Rule::TopThreeWrongPosition), 1),
            ]),
        }
    }
}

/// Players can't make this guess for this kind of race, so a price would never do anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleDoesNotApply {
    pub kind: RaceKind,
    pub rule: Rule,
}

impl fmt::Display for RuleDoesNotApply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let race = match self.kind {
            RaceKind::Main => "main race",
            RaceKind::Sprint => "sprint",
        };
        write!(f, "rule {} does not apply to a {race}", self.rule.id())
    }
}

impl Error for RuleDoesNotApply {}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled(settings: &LeagueScoringSettings, kind: RaceKind) -> Vec<(Rule, i32)> {
        settings.enabled(kind).collect()
    }

    #[test]
    fn a_rule_without_a_price_is_off() {
        let mut settings = LeagueScoringSettings::all_off();
        assert_eq!(enabled(&settings, RaceKind::Main), []);

        settings
            .enable(RaceKind::Main, Rule::FastestLap, 3)
            .unwrap();
        assert_eq!(enabled(&settings, RaceKind::Main), [(Rule::FastestLap, 3)]);

        settings.disable(RaceKind::Main, Rule::FastestLap);
        assert_eq!(enabled(&settings, RaceKind::Main), []);
    }

    #[test]
    fn points_can_be_positive_zero_or_negative() {
        let mut settings = LeagueScoringSettings::all_off();

        for points in [10, 0, -5] {
            settings
                .enable(RaceKind::Main, Rule::CorrectWinner, points)
                .unwrap();
            assert_eq!(
                enabled(&settings, RaceKind::Main),
                [(Rule::CorrectWinner, points)]
            );
        }
    }

    #[test]
    fn a_sprint_has_its_own_prices() {
        let mut settings = LeagueScoringSettings::all_off();
        settings
            .enable(RaceKind::Main, Rule::CorrectWinner, 10)
            .unwrap();
        assert_eq!(enabled(&settings, RaceKind::Sprint), []);

        settings
            .enable(RaceKind::Sprint, Rule::CorrectWinner, 4)
            .unwrap();
        assert_eq!(
            enabled(&settings, RaceKind::Main),
            [(Rule::CorrectWinner, 10)]
        );
        assert_eq!(
            enabled(&settings, RaceKind::Sprint),
            [(Rule::CorrectWinner, 4)]
        );
    }

    #[test]
    fn a_sprint_only_has_rules_about_the_top_three() {
        let mut settings = LeagueScoringSettings::all_off();

        for rule in [Rule::FastestInQualifying, Rule::FastestLap] {
            assert_eq!(
                settings.enable(RaceKind::Sprint, rule, 5),
                Err(RuleDoesNotApply {
                    kind: RaceKind::Sprint,
                    rule
                })
            );
        }
        assert_eq!(settings, LeagueScoringSettings::all_off());
    }

    /// The defaults skip the check in `enable`, so check them here.
    #[test]
    fn a_new_league_starts_with_every_rule_that_applies() {
        let settings = LeagueScoringSettings::default();

        for kind in [RaceKind::Main, RaceKind::Sprint] {
            let rules: Vec<_> = settings.enabled(kind).map(|(rule, _)| rule).collect();
            let expected: Vec<_> = Rule::ALL
                .iter()
                .copied()
                .filter(|rule| rule.applies_to(kind))
                .collect();
            assert_eq!(rules, expected);
        }
    }
}
