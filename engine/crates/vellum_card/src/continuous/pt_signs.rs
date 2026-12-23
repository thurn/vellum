//! Which way each side goes in a change of power and toughness by amounts.

/// The signs of a [`ModifyPtBy`](super::Modification::ModifyPtBy): "+X/+X", "-X/-X", "+X/-X" or "-X/+X".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PtSigns {
    /// "+X/+X": both raise, as Craterhoof Behemoth's.
    Plus,
    /// "-X/-X": both lower, as Death Wind's.
    Minus,
    /// "+X/-X": power raises and toughness lowers.
    PlusMinus,
    /// "-X/+X": power lowers and toughness raises.
    MinusPlus,
}

impl PtSigns {
    /// Whether power goes down.
    #[must_use]
    pub const fn lowers_power(self) -> bool {
        matches!(self, PtSigns::Minus | PtSigns::MinusPlus)
    }

    /// Whether toughness goes down.
    #[must_use]
    pub const fn lowers_toughness(self) -> bool {
        matches!(self, PtSigns::Minus | PtSigns::PlusMinus)
    }

    /// The changes to power and toughness of amounts read as `power` and `toughness`.
    #[must_use]
    pub const fn apply(self, power: i64, toughness: i64) -> (i64, i64) {
        let power = if self.lowers_power() { -power } else { power };
        let toughness = if self.lowers_toughness() {
            -toughness
        } else {
            toughness
        };
        (power, toughness)
    }
}
