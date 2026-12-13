//! Pitwall domain: predictions, race results, scoring rules and what a league pays for them.
//! Pure logic only. No web framework, no database, no async.
//!
//! [`score_calculator::score`] is where it comes together: a prediction, a result and the settings
//! of a league go in, and a breakdown of the points comes out.

pub mod driver;
pub mod league_scoring_settings;
pub mod prediction;
pub mod race_result;
pub mod rules;
pub mod score_calculator;

#[cfg(test)]
mod testing;
