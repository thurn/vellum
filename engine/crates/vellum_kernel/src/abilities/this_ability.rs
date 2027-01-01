//! "This ability", as the effect of an activated ability takes it from the permanent that has it
//! ([`vellum_card::Modification::LoseThisAbility`]): which ability it is, and whether a permanent
//! has lost a borrowed one.
//!
//! Implements: none. Names the ability that an effect in layer 6 takes.

use vellum_card::{AbilityIx, FaceAbility, FaceIx};

use crate::effects::LayerChange;
use crate::layout::Layout;
use crate::object::{AbilityMask, GrantRow, GrantSource};
use crate::state::State;
use crate::table::GameTable;

/// An ability by the card, face and place that print it, however a permanent comes to have it. Two
/// instances of one ability have one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThisAbility<L: Layout> {
    pub card: L::Card,
    pub face: FaceIx,
    pub ability: FaceAbility,
}

impl<L: Layout> ThisAbility<L> {
    /// This ability in layout `M`.
    pub(crate) fn relayout<M: Layout>(self) -> ThisAbility<M> {
        ThisAbility {
            card: crate::relayout::card(self.card),
            face: self.face,
            ability: self.ability,
        }
    }

    /// Whether `row` grants it. A row that lends abilities grants none itself.
    pub fn is_granted_by(self, t: &GameTable, row: GrantRow<L>) -> bool {
        row.as_grant_ref().is_some_and(|grant| {
            let (face, index) = grant.printed(t);
            (grant.card, face, FaceAbility::Grant(index)) == (self.card, self.face, self.ability)
        })
    }
}

impl<L: Layout> State<L> {
    /// The ability that the permanents with `row` lost, for a row that says so
    /// ([`GrantRow::is_loss`]).
    pub(crate) fn lost_by(&self, row: GrantRow<L>) -> Option<ThisAbility<L>> {
        let GrantSource::Effect(index) = row.source else {
            return None;
        };
        match self.layer_effects().nth(index.into())? {
            (_, _, LayerChange::LoseThisAbility(lost)) if row.is_loss() => Some(lost),
            _ => None,
        }
    }

    /// Whether one of the rows `granted` of the table of grants gives an ability or protection,
    /// rather than saying that one was lost.
    pub(crate) fn gives_any(&self, granted: L::AbilityMask) -> bool {
        (self.grant_rows().iter().enumerate()).any(|(k, row)| granted.has_row(k) && !row.is_loss())
    }

    /// Whether the permanent in `slot` lost `ability`, which the row `row` lends it, by a row
    /// between that one and `end`. The other permanents that the row lends to keep it. An ability
    /// lent by a later row stays (see CR 613.7).
    #[inline]
    pub(super) fn lost_loan(
        &self,
        slot: L::Slot,
        row: usize,
        (card, face, ability): (L::Card, FaceIx, FaceAbility),
        end: usize,
    ) -> bool {
        self.grants.any_loss
            && self.lost_after(
                slot,
                row,
                ThisAbility {
                    card,
                    face,
                    ability,
                },
                end,
            )
    }

    /// Whether the merged permanent in `slot` lost the ability `index` of `face` of `card`, a card
    /// under it.
    #[inline]
    pub(super) fn lost_merged(
        &self,
        slot: L::Slot,
        (card, face, index): (L::Card, FaceIx, AbilityIx),
    ) -> bool {
        self.lost_loan(slot, 0, (card, face, FaceAbility::Own(index)), usize::MAX)
    }

    #[cold]
    #[inline(never)]
    fn lost_after(&self, slot: L::Slot, row: usize, ability: ThisAbility<L>, end: usize) -> bool {
        let has = self.granted_to(slot);
        // A row of a loss lends nothing, so the one at `row` is never asked about itself.
        (self.grant_rows().iter().enumerate())
            .take(end)
            .skip(row)
            .any(|(k, &loss)| has.has_row(k) && self.lost_by(loss) == Some(ability))
    }
}
