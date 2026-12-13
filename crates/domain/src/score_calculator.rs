//! Combines hits from the rules with prices from the league settings into points and a breakdown
//! (ADR-001).

use crate::league_scoring_settings::LeagueScoringSettings;
use crate::prediction::Prediction;
use crate::race_result::RaceResult;
use crate::rules::{Hit, Rule};

/// Why a player got their points for one race. This is what gets stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breakdown {
    /// One line per rule the league has on, also if it gave no hits.
    pub lines: Vec<BreakdownLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakdownLine {
    pub rule: Rule,
    pub points_per_hit: i32,
    pub hits: Vec<Hit>,
}

impl Breakdown {
    /// Can be below zero, because a league can give negative points.
    pub fn total(&self) -> i64 {
        self.lines.iter().map(BreakdownLine::points).sum()
    }
}

impl BreakdownLine {
    /// Wider than the price, so no price an admin can think of makes this overflow.
    pub fn points(&self) -> i64 {
        self.hits.len() as i64 * i64::from(self.points_per_hit)
    }
}

/// Scores one prediction for one league. `settings` has to be what the league had when the weekend
/// locked, also when a corrected result is scored again.
pub fn score(
    prediction: &Prediction,
    result: &RaceResult,
    settings: &LeagueScoringSettings,
) -> Breakdown {
    let lines = settings
        .enabled(result.kind)
        .map(|(rule, points_per_hit)| BreakdownLine {
            rule,
            points_per_hit,
            hits: rule.evaluate(prediction, result),
        })
        .collect();

    Breakdown { lines }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race_result::{Finish, RaceKind};
    use crate::testing::{HAM, LEC, NOR, VER, finished, finished_with, predict};

    fn league<const N: usize>(prices: [(Rule, i32); N]) -> LeagueScoringSettings {
        let mut settings = LeagueScoringSettings::all_off();
        for (rule, points) in prices {
            settings.enable(RaceKind::Main, rule, points).unwrap();
        }
        settings
    }

    #[test]
    fn explains_where_the_points_come_from() {
        let prediction = Prediction {
            fastest_lap: Some(HAM),
            ..predict(VER, NOR, LEC)
        };
        let result = RaceResult {
            fastest_lap: Some(HAM),
            ..finished([VER, LEC, NOR, HAM])
        };

        let breakdown = score(&prediction, &result, &LeagueScoringSettings::default());

        assert_eq!(
            breakdown.lines,
            [
                BreakdownLine {
                    rule: Rule::CorrectWinner,
                    points_per_hit: 10,
                    hits: vec![Hit { driver: VER }]
                },
                BreakdownLine {
                    rule: Rule::TopThreeExact,
                    points_per_hit: 5,
                    hits: vec![Hit { driver: VER }]
                },
                BreakdownLine {
                    rule: Rule::TopThreeWrongPosition,
                    points_per_hit: 2,
                    hits: vec![Hit { driver: NOR }, Hit { driver: LEC }]
                },
                BreakdownLine {
                    rule: Rule::FastestInQualifying,
                    points_per_hit: 5,
                    hits: vec![]
                },
                BreakdownLine {
                    rule: Rule::FastestLap,
                    points_per_hit: 5,
                    hits: vec![Hit { driver: HAM }]
                },
            ]
        );
        assert_eq!(
            breakdown
                .lines
                .iter()
                .map(BreakdownLine::points)
                .collect::<Vec<_>>(),
            [10, 5, 4, 0, 5]
        );
        assert_eq!(breakdown.total(), 24);
    }

    /// The example from ADR-001: the same race, the same prediction, two leagues.
    #[test]
    fn two_leagues_score_the_same_race_differently() {
        let prediction = Prediction {
            fastest_lap: Some(VER),
            ..predict(VER, NOR, LEC)
        };
        let result = RaceResult {
            fastest_lap: Some(VER),
            ..finished([VER, HAM, NOR, LEC])
        };

        let a = score(
            &prediction,
            &result,
            &league([(Rule::CorrectWinner, 10), (Rule::FastestLap, 3)]),
        );
        let b = score(&prediction, &result, &league([(Rule::CorrectWinner, 5)]));

        assert_eq!(a.total(), 13);
        assert_eq!(b.total(), 5);
        assert!(
            b.lines.iter().all(|line| line.rule != Rule::FastestLap),
            "a rule that is off is not in the breakdown"
        );
    }

    #[test]
    fn the_total_can_drop_below_zero() {
        let settings = league([(Rule::CorrectWinner, 1), (Rule::TopThreeWrongPosition, -5)]);

        let breakdown = score(
            &predict(VER, NOR, LEC),
            &finished([VER, LEC, NOR]),
            &settings,
        );

        assert_eq!(breakdown.total(), -9);
    }

    #[test]
    fn extreme_prices_do_not_overflow() {
        let result = finished([VER, NOR, LEC]);

        for price in [i32::MAX, i32::MIN] {
            let settings = league([(Rule::CorrectWinner, price), (Rule::TopThreeExact, price)]);
            let breakdown = score(&predict(VER, NOR, LEC), &result, &settings);
            assert_eq!(breakdown.total(), 4 * i64::from(price));
        }
    }

    #[test]
    fn a_sprint_uses_the_sprint_prices() {
        let mut settings = league([(Rule::CorrectWinner, 10)]);
        settings
            .enable(RaceKind::Sprint, Rule::CorrectWinner, 4)
            .unwrap();
        let sprint = RaceResult {
            kind: RaceKind::Sprint,
            ..finished([VER, NOR, LEC])
        };

        assert_eq!(
            score(&predict(VER, NOR, LEC), &sprint, &settings).total(),
            4
        );
    }

    #[test]
    fn a_corrected_result_changes_the_score() {
        let prediction = predict(NOR, VER, LEC);
        let settings = league([(Rule::CorrectWinner, 10), (Rule::TopThreeExact, 5)]);
        let on_the_day = finished([VER, NOR, HAM, LEC]);
        let after_disqualification = finished_with([NOR, HAM, LEC], [(VER, Finish::Disqualified)]);

        assert_eq!(score(&prediction, &on_the_day, &settings).total(), 0);
        assert_eq!(
            score(&prediction, &after_disqualification, &settings).total(),
            20
        );
    }

    #[test]
    fn a_league_with_every_rule_off_gives_no_points() {
        let breakdown = score(
            &predict(VER, NOR, LEC),
            &finished([VER, NOR, LEC]),
            &LeagueScoringSettings::all_off(),
        );

        assert_eq!(breakdown.lines, []);
        assert_eq!(breakdown.total(), 0);
    }
}
