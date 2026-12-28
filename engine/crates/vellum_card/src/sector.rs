//! The three sectors that space sculptor divides the battlefield into.

/// A sector designation ([CR 702.158b]): "A sector designation is a designation a permanent can
/// have. The sector designations are alpha sector, beta sector, and gamma sector."
///
/// [CR 702.158b]: https://yawgatog.com/resources/magic-rules/#R702158b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Sector {
    Alpha,
    Beta,
    Gamma,
}

impl Sector {
    /// Each sector, in the order a player is offered them.
    pub const ALL: [Sector; 3] = [Sector::Alpha, Sector::Beta, Sector::Gamma];

    /// The sector a player chose by its place in [`Sector::ALL`], if there is one there.
    pub const fn from_index(index: u8) -> Option<Sector> {
        match index {
            0 => Some(Sector::Alpha),
            1 => Some(Sector::Beta),
            2 => Some(Sector::Gamma),
            _ => None,
        }
    }
}
