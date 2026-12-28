//! The mana symbols of some colors in the mana costs of permanents and of cards in graveyards, as
//! chroma counts them ([`Amount::ManaSymbols`](vellum_card::Amount::ManaSymbols)), and the total
//! mana value of permanents and the counters on them.
//!
//! Implements: none. Chroma is an ability word, which has no rule of its own (see CR 207.2c).

use vellum_card::mana::devotion_symbols;
use vellum_card::{Colors, Filter, Objects, Words};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::state::State;
use crate::static_ability::{GraveyardScope, graveyard_cards, permanents_or_others};
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The mana symbols of `colors` in the mana cost of the object in `slot`: of one token of a
    /// stack, its own. The cost is a copiable value (see CR 707.2), and an object with no mana cost
    /// has no symbols (see CR 202.1b).
    pub fn mana_symbols_of(&self, t: &GameTable, slot: L::Slot, colors: Colors) -> usize {
        let symbols = devotion_symbols(self.copiable(slot).mana_cost(t), colors);
        usize::try_from(symbols).unwrap_or(usize::MAX)
    }

    /// [`Self::mana_symbols_of`] of each token in the stack in `slot`, together.
    pub fn mana_symbols_on_each(&self, t: &GameTable, slot: L::Slot, colors: Colors) -> usize {
        let tokens = usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX);
        self.mana_symbols_of(t, slot, colors).saturating_mul(tokens)
    }

    /// The mana symbols of `colors` in the mana costs of the cards in the graveyards `scope` names
    /// that pass `filter`: Umbra Stalker's "the number of black mana symbols in the mana costs of
    /// cards in your graveyard". Which cards count is as [`State::graveyard_cards_passing`] says.
    #[cold]
    #[inline(never)]
    pub fn graveyard_mana_symbols(
        &self,
        t: &GameTable,
        (scope, filter): (GraveyardScope, Filter),
        colors: Colors,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        (self.graveyard_owners(scope, you).in_seat_order())
            .flat_map(|seat| self.graveyard(seat).iter().copied())
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && self.passes_printed(t, slot, filter, words)
            })
            .map(|slot| self.mana_symbols_of(t, slot, colors))
            .fold(0, usize::saturating_add)
    }

    /// The mana symbols that the characteristic-defining ability of a card off the battlefield
    /// counts (see CR 604.3), for `you`, its owner. A card in a shared zone has no owner, so none
    /// of the permanents or graveyards is its own.
    #[cold]
    #[inline(never)]
    pub(super) fn mana_symbols_elsewhere(
        &self,
        t: &GameTable,
        (objects, colors): (&Objects, Colors),
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        if let Some(cards) = graveyard_cards(objects) {
            return self.graveyard_mana_symbols(t, cards, colors, you, words);
        }
        // Off the battlefield, every permanent is another one.
        let filter = permanents_or_others(objects)
            .expect("the card table refuses to define a power by the symbols of other objects");
        self.permanents_passing(t, filter, you, words)
            .map(|slot| self.mana_symbols_on_each(t, slot, colors))
            .fold(0, usize::saturating_add)
    }

    /// The counters of `kind` on the permanent in `slot`, counting those of each stacked token.
    pub fn counters_on_each(&self, slot: L::Slot, kind: vellum_card::CounterKind) -> usize {
        use crate::layout::Number as _;
        let counters = usize::try_from(self.counters_of(slot, kind).to_i64()).unwrap_or(0);
        counters.saturating_mul(usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
    }

    /// The total mana value of the permanents `filter` accepts, which the characteristic-defining
    /// ability of a card off the battlefield counts (see CR 604.3): Ancient Ooze's "the total mana
    /// value of other creatures you control". Off the battlefield, every permanent is another one.
    /// Each token of a stack counts.
    #[cold]
    #[inline(never)]
    pub(super) fn mana_values_elsewhere(
        &self,
        t: &GameTable,
        filter: Filter,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        let total = (self.permanents_passing(t, filter, you, words))
            .map(|slot| (self.mana_value(t, slot)).saturating_mul(self.multiplicity(slot)))
            .fold(0, u64::saturating_add);
        usize::try_from(total).unwrap_or(usize::MAX)
    }
}
