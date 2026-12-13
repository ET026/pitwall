//! Shorthand for tests. The drivers are only labels, the results are made up.

use crate::driver::DriverId;
use crate::prediction::{Prediction, TopThree};
use crate::race_result::{Classification, Finish, RaceKind, RaceResult};

pub const VER: DriverId = DriverId::new(101);
pub const NOR: DriverId = DriverId::new(102);
pub const LEC: DriverId = DriverId::new(103);
pub const HAM: DriverId = DriverId::new(104);

/// A prediction with only a top three.
pub fn predict(first: DriverId, second: DriverId, third: DriverId) -> Prediction {
    Prediction {
        top_three: TopThree::new(first, second, third).unwrap(),
        fastest_in_qualifying: None,
        fastest_lap: None,
    }
}

/// A main race with these drivers classified in this order, and nothing else known.
pub fn finished<const N: usize>(drivers: [DriverId; N]) -> RaceResult {
    finished_with(drivers, [])
}

/// Like [`finished`], plus drivers who were not classified.
pub fn finished_with<const N: usize, const M: usize>(
    drivers: [DriverId; N],
    others: [(DriverId, Finish); M],
) -> RaceResult {
    let classified = drivers.into_iter().zip((1..).map(Finish::Position));
    RaceResult {
        kind: RaceKind::Main,
        classification: Classification::new(classified.chain(others)).unwrap(),
        fastest_in_qualifying: None,
        fastest_lap: None,
    }
}
