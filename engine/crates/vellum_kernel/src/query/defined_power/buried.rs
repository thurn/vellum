//! The greatest power among cards in graveyards.
//!
//! Implements: none. Reads the graveyards; the parent module owns the rule that gives a card
//! there its power.

use vellum_card::{Amount, Filter, Words};

use super::CardAmount;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::object::Flag;
use crate::state::State;
use crate::static_ability::GraveyardScope;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The greatest power among the cards in the graveyards `scope` names that pass `filter`, and
    /// 0 with none, as "the greatest power among creature cards in your graveyard" reads it. Which
    /// cards count is as [`State::graveyard_cards_passing`] says. Each has the power it has in the
    /// graveyard, where its characteristic-defining ability applies (see CR 604.3), whose amounts
    /// `defined` reads: the layers call this as they apply. A greatest power below 0 counts as 0,
    /// as every [`Amount`] does.
    #[cold]
    #[inline(never)]
    pub fn greatest_graveyard_power(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
        filter: Filter,
        words: &Words,
        defined: CardAmount<'_, L>,
    ) -> usize {
        let greatest = (self.graveyard_owners(scope, you).in_seat_order())
            .flat_map(|seat| self.graveyard(seat).iter().copied())
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && (matches!(filter, Filter::Any)
                        || self.passes_printed(t, slot, filter, words))
            })
            .map(|slot| {
                let read = |amount: &Amount, you, words: &Words| defined(slot, amount, you, words);
                self.trace_pt_by(t, slot, &read, &mut |_, _, _| {})
                    .0
                    .to_i64()
            })
            .max();
        usize::try_from(greatest.unwrap_or(0)).unwrap_or(0)
    }
}
