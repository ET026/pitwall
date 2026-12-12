//! Pitwall domain: predictions, race results, scoring rules and leaderboards.
//! Pure logic only. No web framework, no database, no async.

pub mod league_settings;
pub mod prediction;
pub mod race_result;
pub mod rules;
pub mod score_calculator;

#[cfg(test)]
mod tests {
    #[test]
    fn workspace_runs_tests() {
        assert_eq!(2 + 2, 4);
    }
}
