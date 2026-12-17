//! Who plays in a league.

/// Identifies one player. Whoever creates a `PlayerId` has to make sure it keeps pointing to the
/// same player. The domain only compares them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(u64);

impl PlayerId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}
