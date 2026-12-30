//! The supertypes copiable values have with the exceptions of the copy effects that made them.
//!
//! Implements: none. The parent module declares the rules of copy exceptions.

use vellum_card::{CopyChange, Supertypes};

use super::Copiable;
use super::additions::AdditionList as _;
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// The supertypes of the face that is up without those the exceptions take away and with
    /// those they give, in the order the copy effects made them ([CR 707.9b]): "Some copy
    /// effects modify a characteristic as part of the copying process. The final set of values
    /// for that characteristic becomes part of the copiable values of the copy." What layer 1
    /// gives a copy ([`crate::State::copy_supertypes`]), so the legend rule reads them.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    #[cold]
    #[inline(never)]
    pub fn excepted_supertypes(self, t: &GameTable) -> Supertypes {
        (self.additions.iter())
            .flat_map(|addition| addition.changes(t))
            .fold(self.supertypes(t), |supertypes, change| match *change {
                CopyChange::WithoutSupertypes(removed) => supertypes.minus(removed),
                CopyChange::WithSupertypes(given) => supertypes.union(given),
                CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::GroupPowerToughness
                | CopyChange::HalfLastPowerToughnessUp
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::KeepColors
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
                | CopyChange::CreatureType(_)
                | CopyChange::OnlySubtype(_)
                | CopyChange::Name(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutSoulbond
                | CopyChange::WithoutManaCost
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::IfCreature { .. }
                | CopyChange::IfNotCreature(_)
                | CopyChange::AddKeywords(_) => supertypes,
            })
    }

    /// Whether an exception made after the one at `place` takes away or gives a supertype.
    pub(super) fn changes_supertypes_after(&self, place: usize, t: &GameTable) -> bool {
        (self.additions.iter().skip(place + 1))
            .flat_map(|addition| addition.changes(t))
            .any(|change| {
                matches!(
                    change,
                    CopyChange::WithoutSupertypes(_) | CopyChange::WithSupertypes(_)
                )
            })
    }
}
