//! What the cards exiled with one source have: their number, types, colors, and total power and
//! mana value.
//!
//! Implements: none. Reads the exile zone; other modules own the rules that link the cards.

use vellum_card::{Amount, Types, Words};

use super::CardAmount;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The number of card types among the cards exiled with `source` (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." A token is not a card.
    #[cold]
    #[inline(never)]
    pub fn exiled_card_types(&self, t: &GameTable, source: ObjectRef<L>) -> u32 {
        let mut types = Types::NONE;
        for slot in self.exiled_with(t, source).iter() {
            if self.object(slot).is_token() {
                continue;
            }
            types = types.union(if t.can(Capability::OtherZoneCharacteristics) {
                self.types_without_reach(t, slot)
            } else {
                self.definition(slot).face(t).types
            });
        }
        types.0.count_ones()
    }

    /// The number of cards exiled with `source` (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." A token is not a card.
    #[cold]
    #[inline(never)]
    pub fn exiled_with_count(&self, t: &GameTable, source: ObjectRef<L>) -> u32 {
        let mut count = 0u32;
        for slot in self.exiled_with(t, source).iter() {
            if !self.object(slot).is_token() {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// The total power of the cards exiled with `source` (see [CR 702.167c]): "An ability of a
    /// permanent may refer to the exiled cards used to craft it." Each has the power it has in
    /// exile, where its characteristic-defining ability applies (see [CR 604.3]):
    /// "Characteristic-defining abilities function in all zones." A token is not a card. A total
    /// below 0 counts as 0, as every [`Amount`] does.
    ///
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    #[cold]
    #[inline(never)]
    pub fn exiled_power(&self, t: &GameTable, source: ObjectRef<L>) -> usize {
        self.exiled_power_by(t, source, &|slot, amount, you, words| {
            self.defined(t, slot, amount, you, words)
        })
    }

    /// [`State::exiled_power`] with the amounts of each card's own abilities read by `defined`,
    /// which the layers call as they apply.
    pub fn exiled_power_by(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        defined: CardAmount<'_, L>,
    ) -> usize {
        use crate::layout::Number as _;
        let total = (self.exiled_with(t, source).iter())
            .filter(|&slot| !self.object(slot).is_token())
            .map(|slot| {
                let read = |amount: &Amount, you, words: &Words| defined(slot, amount, you, words);
                self.trace_pt_by(t, slot, &read, &mut |_, _, _| {})
                    .0
                    .to_i64()
            })
            .fold(0, i64::saturating_add);
        usize::try_from(total).unwrap_or(0)
    }

    /// The total mana value of the cards exiled with `source` (see [CR 607.3]): "If that ability
    /// asks for any information about the exiled card, such as a characteristic or mana value, it
    /// gets multiple answers. If these answers are used to determine the value of a variable, the
    /// sum of the answers is used." A token is not a card.
    ///
    /// [CR 607.3]: https://yawgatog.com/resources/magic-rules/#R6073
    #[cold]
    #[inline(never)]
    pub fn exiled_mana_value(&self, t: &GameTable, source: ObjectRef<L>) -> usize {
        let total = (self.exiled_with(t, source).iter())
            .filter(|&slot| !self.object(slot).is_token())
            .map(|slot| self.mana_value(t, slot))
            .fold(0, u64::saturating_add);
        usize::try_from(total).unwrap_or(usize::MAX)
    }

    /// The number of colors among the cards exiled with `source`, at most five (see
    /// [CR 105.1]): "There are five colors in the Magic game: white, blue, black, red, and
    /// green." A token is not a card. The layers call this as they apply layer 7a, after listing the
    /// effects that change the colors of cards in other zones ([`State::reaching`]), which apply
    /// in layer 5.
    ///
    /// [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
    #[cold]
    #[inline(never)]
    pub fn exiled_colors_count(&self, t: &GameTable, source: ObjectRef<L>) -> usize {
        let colors = (self.exiled_with(t, source).iter())
            .filter(|&slot| !self.object(slot).is_token())
            .fold(vellum_card::Colors::NONE, |colors, slot| {
                colors.union(self.colors(t, slot))
            });
        colors.0.count_ones() as usize
    }
}
