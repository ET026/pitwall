//! Who a prediction or a result is about.

/// Identifies one person, for as long as Pitwall exists.
///
/// This is not the number on the car: that can go to someone else next season, and then an old
/// prediction would suddenly be about another driver. Whoever creates a `DriverId` has to make
/// sure it keeps pointing to the same person. The domain only compares them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DriverId(u64);

impl DriverId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}
