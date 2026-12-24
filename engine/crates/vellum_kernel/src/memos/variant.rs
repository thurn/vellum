//! Which memos of one object replace each other.
//!
//! Implements: none. Compares what the store holds.

use super::{Layout, Memo};

impl<L: Layout> Memo<L> {
    /// Whether `other` duplicates this memo on the same object. A permanent can use
    /// several different abilities or convoke several different spells in a turn.
    #[inline]
    pub(super) fn same_variant(self, other: Memo<L>) -> bool {
        match (self, other) {
            (Memo::Convoked(a), Memo::Convoked(b))
            | (Memo::CrewedBy(a), Memo::CrewedBy(b))
            | (Memo::WasAttachedTo(a), Memo::WasAttachedTo(b)) => a == b,
            (Memo::ColorSpent(a, _), Memo::ColorSpent(b, _)) => a == b,
            (Memo::LorePutBy(a), Memo::LorePutBy(b)) => a == b,
            (Memo::Resolutions(a, _), Memo::Resolutions(b, _)) => a == b,
            (Memo::AbilityUsedThisTurn(a), Memo::AbilityUsedThisTurn(b))
            | (Memo::AbilityUsedOnce(a), Memo::AbilityUsedOnce(b)) => a == b,
            // Several cards may be spliced onto one spell, two copies of one card among them
            // (see CR 702.47b: "You can't splice any one card onto the same spell more than
            // once", which says nothing of another card with the same name).
            (Memo::Spliced(_), Memo::Spliced(_)) => false,
            // A source may hold several effects, one memo for each timestamp.
            (Memo::Holds(a), Memo::Holds(b)) => a == b,
            // An object may have had several modes chosen, one memo for each.
            (Memo::ModeChosen { .. }, Memo::ModeChosen { .. })
            | (Memo::ModeChosenThisTurn { .. }, Memo::ModeChosenThisTurn { .. }) => self == other,
            // A card remembers one thing its cost's creature attacked, a player or a
            // planeswalker.
            (
                Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_),
                Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_),
            ) => true,
            _ => std::mem::discriminant(&self) == std::mem::discriminant(&other),
        }
    }
}
