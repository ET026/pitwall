//! Pitwall domain: predictions, race results, scoring rules, what a league pays for them, and the
//! leaderboard. Pure logic only. No web framework, no database, no async.
//!
//! [`score_calculator::score`] is where it comes together: a prediction, a result and the settings
//! of a league go in, and a breakdown of the points comes out. [`leaderboard::rank`] turns those
//! points into the ranking of a league.

pub mod driver;
pub mod leaderboard;
pub mod league_scoring_settings;
pub mod player;
pub mod prediction;
pub mod race_result;
pub mod rules;
pub mod score_calculator;

#[cfg(test)]
mod testing;
