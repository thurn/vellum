//! What the cards exiled with one source have: their number, types, colors, and total power,
//! toughness and mana value.
//!
//! Implements: none. Reads the exile zone; other modules own the rules that link the cards.

use vellum_card::{Amount, Filter, Objects, Types, Words, Zone};

use super::CardAmount;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::state::{ObjectRef, State, ZoneKey};
use crate::table::{Capability, GameTable};

/// Which of the cards exiled with a permanent an amount reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExiledCards {
    /// "The exiled cards used to craft it": [`Objects::ExiledWithThis`].
    Every,
    /// "The exiled creature card": those of one of these card types in exile, named by
    /// [`Objects::Matching`]. A land that was a creature as it was exiled is not one.
    OfType(Types),
    /// "The last creature card exiled with it": [`Objects::LastExiledCreatureWithThis`].
    LastCreature,
}

impl ExiledCards {
    /// The exiled cards that `objects` names, if they are what the layers can read.
    #[must_use]
    pub const fn of(objects: &Objects) -> Option<ExiledCards> {
        if matches!(objects, Objects::ExiledWithThis) {
            Some(ExiledCards::Every)
        } else if matches!(objects, Objects::LastExiledCreatureWithThis) {
            Some(ExiledCards::LastCreature)
        } else if let Objects::Matching(Objects::ExiledWithThis, Filter::Types(types)) = objects {
            Some(ExiledCards::OfType(*types))
        } else {
            None
        }
    }
}

/// Which of a card's two combat numbers a total adds up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtStat {
    Power,
    Toughness,
}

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
            types = types.union(self.types_in_exile(t, slot));
        }
        types.0.count_ones()
    }

    /// The number of the `cards` exiled with `source` (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." A token is not a card.
    #[cold]
    #[inline(never)]
    pub fn exiled_with_count(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        cards: ExiledCards,
    ) -> u32 {
        self.exiled_cards(t, source, cards).count()
    }

    /// Those of the cards exiled with `source` that `cards` names. A token is not a card.
    fn exiled_cards(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        cards: ExiledCards,
    ) -> Bitboard<L::Slot> {
        let exiled = self.exiled_with(t, source);
        match cards {
            ExiledCards::Every => exiled.filter(|slot| !self.object(slot).is_token()),
            ExiledCards::OfType(types) => exiled.filter(|slot| {
                !self.object(slot).is_token() && self.types_in_exile(t, slot).intersects(types)
            }),
            ExiledCards::LastCreature => {
                (self.last_exiled_creature(t, source)).map_or(Bitboard::EMPTY, Bitboard::single)
            }
        }
    }

    /// "The last creature card exiled with" `source`, if one is still in exile. The links of the
    /// cards are kept in the order the cards were exiled.
    #[cold]
    #[inline(never)]
    pub fn last_exiled_creature(&self, t: &GameTable, source: ObjectRef<L>) -> Option<L::Slot> {
        let creatures = self.exiled_cards(t, source, ExiledCards::OfType(Types::CREATURE));
        self.last_linked(creatures)
    }

    /// The total power or toughness, as `stat` says, of the `cards` exiled with `source` (see
    /// [CR 702.167c]): "An ability of a permanent may refer to the exiled cards used to craft it."
    /// Each has what it has in exile, where its characteristic-defining ability applies (see
    /// [CR 604.3]): "Characteristic-defining abilities function in all zones." So does a
    /// noncreature card with a printed power and toughness, such as a Vehicle (see CR 208.3). A
    /// token is not a card. A total below 0 counts as 0, as every [`Amount`] does.
    ///
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    #[cold]
    #[inline(never)]
    pub fn exiled_total(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        cards: ExiledCards,
        stat: PtStat,
    ) -> usize {
        self.exiled_total_by(t, source, (cards, stat), &|slot, amount, you, words| {
            self.defined(t, slot, amount, you, words)
        })
    }

    /// [`State::exiled_total`] with the amounts of each card's own abilities read by `defined`,
    /// which the layers call as they apply.
    pub fn exiled_total_by(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        (cards, stat): (ExiledCards, PtStat),
        defined: CardAmount<'_, L>,
    ) -> usize {
        let total = self.signed_exiled_total(t, source, (cards, stat), defined);
        usize::try_from(total).unwrap_or(0)
    }

    /// [`State::exiled_total_by`] where the number can be below zero: a calculation that sets a
    /// creature's power or toughness keeps a negative result (see [CR 107.1b]): "If a calculation or
    /// comparison needs to use a negative value, it does so."
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    pub fn signed_exiled_total(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        (cards, stat): (ExiledCards, PtStat),
        defined: CardAmount<'_, L>,
    ) -> i64 {
        use crate::layout::Number as _;
        (self.exiled_cards(t, source, cards).iter())
            .map(|slot| {
                let read = |amount: &Amount, you, words: &Words| defined(slot, amount, you, words);
                let (power, toughness) = self.trace_pt_by(t, slot, &read, &mut |_, _, _| {});
                match stat {
                    PtStat::Power => power.to_i64(),
                    PtStat::Toughness => toughness.to_i64(),
                }
            })
            .fold(0, i64::saturating_add)
    }

    /// `amount` as a power or toughness definition totaling exiled cards linked to `slot`, keeping
    /// a total below zero (see [CR 107.1b]); `None` for any other amount.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    pub(super) fn signed_exiled_definition(
        &self,
        t: &GameTable,
        slot: L::Slot,
        amount: &Amount,
    ) -> Option<i64> {
        let (objects, stat) = if let Amount::Power(objects) = amount {
            (objects, PtStat::Power)
        } else if let Amount::Toughness(objects) = amount {
            (objects, PtStat::Toughness)
        } else {
            return None;
        };
        let cards = ExiledCards::of(objects)?;
        Some(self.signed_exiled_total(
            t,
            self.object_ref(slot),
            (cards, stat),
            &|card, amount, you, words| self.defined(t, card, amount, you, words),
        ))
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

    /// The card types that at least `cards` of the cards exiled to craft the card in `slot` have in
    /// exile, asked before that card has returned (see [CR 702.167c]): "This refers to cards in exile
    /// that were exiled to pay the activation cost of the craft ability that put this permanent onto
    /// the battlefield." A token is not a card. None for a card that no craft ability exiled.
    ///
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    #[cold]
    #[inline(never)]
    pub fn types_shared_to_craft(&self, t: &GameTable, slot: L::Slot, cards: u8) -> Types {
        let materials = self.materials_to_craft(slot);
        let materials = materials.filter(|slot| !self.object(slot).is_token());
        (0..u16::BITS)
            .map(|k| Types(1 << k))
            .filter(|&one| {
                let of_it = materials.filter(|slot| self.types_in_exile(t, slot).intersects(one));
                of_it.count() >= u32::from(cards)
            })
            .fold(Types::NONE, Types::union)
    }

    fn types_in_exile(&self, t: &GameTable, slot: L::Slot) -> Types {
        if t.can(Capability::OtherZoneCharacteristics) {
            self.types_without_reach(t, slot)
        } else {
            self.definition(slot).face(t).types
        }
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

impl<L: Layout> State<L> {
    /// The number of cards `you` own in exile, those exiled face down included, and none for a
    /// card in a shared zone, which has no owner. A token or a copy of a card there is not a card
    /// (see [CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_owned_in_exile(&self, you: Option<Seat>) -> usize {
        you.map_or(0, |you| {
            (self.zone(ZoneKey::Of(you, Zone::Exile)).iter())
                .filter(|&slot| {
                    let object = self.object(slot);
                    object.owner() == Some(you)
                        && !object.is_token()
                        && !object.flags().has(Flag::Copy)
                })
                .count()
        })
    }

    /// The number of cards in exile, whoever owns them, those exiled face down included. A token
    /// or a copy of a card there is not a card (see [CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_in_exile(&self) -> usize {
        self.in_zone(Zone::Exile)
            .iter()
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token() && !object.flags().has(Flag::Copy)
            })
            .count()
    }
}
