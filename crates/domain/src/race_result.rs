//! The official outcome of a race, possibly corrected later (penalties).

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::driver::DriverId;

/// A league sets its prices per kind of race, and a sprint has fewer rules (ADR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RaceKind {
    Main,
    Sprint,
}

/// Everything the rules need to know about one race.
///
/// `None` means we don't know, for example because the timing data is missing. The rest of the
/// result still counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceResult {
    pub kind: RaceKind,
    pub classification: Classification,
    /// First in the qualifying classification. Grid penalties don't change this.
    pub fastest_in_qualifying: Option<DriverId>,
    pub fastest_lap: Option<DriverId>,
}

/// How the race ended for one driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// Classified in this position, starting at 1.
    Position(u8),
    DidNotFinish,
    DidNotStart,
    Disqualified,
}

/// How the race ended for every driver. Positions run from 1 without gaps, and nobody shares one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification(BTreeMap<DriverId, Finish>);

impl Classification {
    /// The drivers can be in any order. Include the ones who were not classified.
    ///
    /// A missing position and a list of fewer than three drivers are errors, because scoring an
    /// incomplete top three would quietly give players too few points. Other missing drivers can't
    /// be noticed here: whoever imports a result has to compare it with the drivers who took part.
    pub fn new(
        finishes: impl IntoIterator<Item = (DriverId, Finish)>,
    ) -> Result<Self, InvalidClassification> {
        let mut by_driver = BTreeMap::new();
        for (driver, finish) in finishes {
            if by_driver.insert(driver, finish).is_some() {
                return Err(InvalidClassification::DuplicateDriver(driver));
            }
        }

        if by_driver.len() < 3 {
            return Err(InvalidClassification::TooFewDrivers(by_driver.len()));
        }

        let mut positions: Vec<u8> = by_driver
            .values()
            .filter_map(|finish| match finish {
                Finish::Position(position) => Some(*position),
                Finish::DidNotFinish | Finish::DidNotStart | Finish::Disqualified => None,
            })
            .collect();
        positions.sort_unstable();

        if positions.is_empty() {
            return Err(InvalidClassification::NobodyClassified);
        }
        for (found, expected) in positions.into_iter().zip(1..) {
            if usize::from(found) != expected {
                return Err(InvalidClassification::UnexpectedPosition { expected, found });
            }
        }

        Ok(Self(by_driver))
    }

    /// `None` if the driver did not take part in this race.
    pub fn finish_of(&self, driver: DriverId) -> Option<Finish> {
        self.0.get(&driver).copied()
    }

    /// `None` if the driver did not take part or was not classified.
    pub fn position_of(&self, driver: DriverId) -> Option<u8> {
        match self.finish_of(driver)? {
            Finish::Position(position) => Some(position),
            Finish::DidNotFinish | Finish::DidNotStart | Finish::Disqualified => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidClassification {
    DuplicateDriver(DriverId),
    NobodyClassified,
    /// No race has fewer than three drivers, so the rest is missing.
    TooFewDrivers(usize),
    /// A position is missing or used twice.
    UnexpectedPosition {
        expected: usize,
        found: u8,
    },
}

impl fmt::Display for InvalidClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateDriver(driver) => {
                write!(f, "driver {} is in the result more than once", driver.get())
            }
            Self::NobodyClassified => write!(f, "the result has no classified drivers"),
            Self::TooFewDrivers(found) => write!(f, "the result has only {found} drivers"),
            Self::UnexpectedPosition { expected, found } => {
                write!(
                    f,
                    "expected a driver in position {expected}, found position {found}"
                )
            }
        }
    }
}

impl Error for InvalidClassification {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{HAM, LEC, NOR, VER};
    use Finish::{DidNotFinish, DidNotStart, Disqualified, Position};

    #[test]
    fn a_normal_race_gives_every_driver_a_position() {
        let classification =
            Classification::new([(LEC, Position(3)), (VER, Position(1)), (NOR, Position(2))])
                .unwrap();

        assert_eq!(classification.position_of(VER), Some(1));
        assert_eq!(classification.position_of(NOR), Some(2));
        assert_eq!(classification.position_of(LEC), Some(3));
    }

    #[test]
    fn drivers_without_a_position_have_a_reason() {
        let classification = Classification::new([
            (VER, Position(1)),
            (NOR, DidNotFinish),
            (LEC, Disqualified),
            (HAM, DidNotStart),
        ])
        .unwrap();

        for (driver, reason) in [(NOR, DidNotFinish), (LEC, Disqualified), (HAM, DidNotStart)] {
            assert_eq!(classification.position_of(driver), None);
            assert_eq!(classification.finish_of(driver), Some(reason));
        }
    }

    #[test]
    fn a_driver_who_did_not_take_part_has_no_finish() {
        let classification =
            Classification::new([(VER, Position(1)), (NOR, Position(2)), (LEC, Position(3))])
                .unwrap();

        assert_eq!(classification.finish_of(HAM), None);
        assert_eq!(classification.position_of(HAM), None);
    }

    #[test]
    fn two_drivers_cannot_share_a_position() {
        assert_eq!(
            Classification::new([(VER, Position(1)), (NOR, Position(2)), (LEC, Position(2))]),
            Err(InvalidClassification::UnexpectedPosition {
                expected: 3,
                found: 2
            })
        );
    }

    #[test]
    fn a_missing_position_means_the_result_is_incomplete() {
        assert_eq!(
            Classification::new([(VER, Position(1)), (LEC, Position(3)), (HAM, Position(4))]),
            Err(InvalidClassification::UnexpectedPosition {
                expected: 2,
                found: 3
            })
        );
        assert_eq!(
            Classification::new([(VER, Position(0)), (NOR, Position(1)), (LEC, Position(2))]),
            Err(InvalidClassification::UnexpectedPosition {
                expected: 1,
                found: 0
            })
        );
    }

    #[test]
    fn a_driver_cannot_be_in_the_result_twice() {
        assert_eq!(
            Classification::new([(VER, Position(1)), (VER, Disqualified)]),
            Err(InvalidClassification::DuplicateDriver(VER))
        );
    }

    #[test]
    fn a_result_without_classified_drivers_is_not_a_result() {
        assert_eq!(
            Classification::new([(VER, DidNotStart), (NOR, DidNotStart), (LEC, DidNotFinish)]),
            Err(InvalidClassification::NobodyClassified)
        );
    }

    #[test]
    fn a_result_that_stops_before_the_third_driver_is_incomplete() {
        assert_eq!(
            Classification::new([]),
            Err(InvalidClassification::TooFewDrivers(0))
        );
        assert_eq!(
            Classification::new([(VER, Position(1)), (NOR, Position(2))]),
            Err(InvalidClassification::TooFewDrivers(2))
        );
    }

    #[test]
    fn a_race_can_end_with_fewer_than_three_classified_drivers() {
        let classification =
            Classification::new([(VER, Position(1)), (NOR, DidNotFinish), (LEC, DidNotFinish)]);

        assert!(classification.is_ok());
    }

    #[test]
    fn the_highest_possible_position_is_not_a_problem() {
        let drivers = (1..=u8::MAX).map(|n| (DriverId::new(n.into()), Position(n)));

        assert!(Classification::new(drivers).is_ok());
    }
}
