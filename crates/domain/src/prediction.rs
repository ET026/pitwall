//! What a player predicted for one race (ADR-004).

use std::error::Error;
use std::fmt;

use crate::driver::DriverId;

/// A prediction for one race. A sprint is a race of its own, so a sprint weekend has two.
///
/// Every guess except the top three is optional. `None` means the player left it empty, or that
/// the question did not exist yet when they predicted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prediction {
    pub top_three: TopThree,
    pub fastest_in_qualifying: Option<DriverId>,
    pub fastest_lap: Option<DriverId>,
}

/// Three different drivers, in the order the player expects them to finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopThree([DriverId; 3]);

impl TopThree {
    pub fn new(
        first: DriverId,
        second: DriverId,
        third: DriverId,
    ) -> Result<Self, DuplicateDriver> {
        if first == second || first == third {
            return Err(DuplicateDriver(first));
        }
        if second == third {
            return Err(DuplicateDriver(second));
        }
        Ok(Self([first, second, third]))
    }

    pub const fn winner(&self) -> DriverId {
        self.0[0]
    }

    /// Each driver with the position the player gave them, starting at 1.
    pub fn positions(&self) -> impl Iterator<Item = (DriverId, u8)> {
        self.0.into_iter().zip(1..)
    }
}

/// The same driver was picked for two places in the top three.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicateDriver(pub DriverId);

impl fmt::Display for DuplicateDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "driver {} is in the top three more than once",
            self.0.get()
        )
    }
}

impl Error for DuplicateDriver {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{LEC, NOR, VER};

    #[test]
    fn a_top_three_keeps_the_order_of_the_player() {
        let top_three = TopThree::new(VER, NOR, LEC).unwrap();

        assert_eq!(top_three.winner(), VER);
        assert_eq!(
            top_three.positions().collect::<Vec<_>>(),
            [(VER, 1), (NOR, 2), (LEC, 3)]
        );
    }

    #[test]
    fn a_driver_cannot_be_in_the_top_three_twice() {
        assert_eq!(TopThree::new(VER, VER, LEC), Err(DuplicateDriver(VER)));
        assert_eq!(TopThree::new(VER, NOR, VER), Err(DuplicateDriver(VER)));
        assert_eq!(TopThree::new(VER, NOR, NOR), Err(DuplicateDriver(NOR)));
        assert_eq!(TopThree::new(VER, VER, VER), Err(DuplicateDriver(VER)));
    }
}
