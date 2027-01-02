//! The power of a spell, read of the card it is or would be.
//!
//! Implements: none. Reads the amounts that the parent module's rule for a card's power names.

use vellum_card::{Amount, FaceIx, Filter, Objects, Quality, Stat, Types, Words, Zone};

use crate::filter::foretold_you_own;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::static_ability::{
    GraveyardScope, HandScope, exiled_you_own, graveyard_cards, most_in_an_opponents_hand,
};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The power and toughness of the spell that `player` casts, or would cast, from the card in `slot` with
    /// `face`. The spell is on the stack as its cost is determined (see
    /// [CR 601.2a]): "a player first moves that card (or that copy of a card) from where it is to
    /// the stack." So a characteristic-defining ability of a card that is still in a hand, a
    /// graveyard or exile is read as if the card had left: Sylvan Yeti in a hand of five cards would
    /// be a spell with power 4. No announced X matters: the card table refuses either defined by the
    /// card's own mana value. A game with no such ability reads the face.
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    #[cold]
    #[inline(never)]
    pub fn spell_power_toughness(
        &self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
    ) -> (i64, i64) {
        let values = self.copiable(slot).turned(t, face);
        if !(t.can(Capability::DefinesPt)
            || t.can(Capability::ReachesElsewhere) && self.reaches_elsewhere())
        {
            return (values.power(t).to_i64(), values.toughness(t).to_i64());
        }
        let read = |amount: &Amount, you, words: &Words| {
            self.defined_of_spell(t, slot, amount, you, words)
        };
        let (power, toughness) = self.pt_of_values(
            t,
            values,
            (slot, Zone::Stack, Some(player)),
            Some(player),
            &read,
            &mut |_, _, _| {},
        );
        (power.to_i64(), toughness.to_i64())
    }

    /// [`State::defined`] of a card as a spell: no count includes the card itself where it still
    /// is.
    fn defined_of_spell(
        &self,
        t: &GameTable,
        slot: L::Slot,
        amount: &Amount,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        let part = |amount| self.defined_of_spell(t, slot, amount, you, words);
        if let Amount::Times(n, amount) = *amount {
            return usize::from(n) * part(amount);
        } else if let Amount::Plus(n, amount) = *amount {
            return usize::from(n) + part(amount);
        } else if let Amount::Sum(a, b) = *amount {
            return part(a) + part(b);
        } else if let Amount::DividedBy { of, by } = *amount {
            return part(of) / usize::from(by);
        } else if let Amount::Half { of, round_up } = *amount {
            let whole = part(of);
            return if round_up {
                whole.div_ceil(2)
            } else {
                whole / 2
            };
        } else if let Amount::AtMost(most, amount) = *amount {
            return part(amount).min(usize::from(most));
        } else if let Amount::Greatest(Stat::ManaValue, &Objects::And(a, b)) = *amount {
            return part(&Amount::Greatest(Stat::ManaValue, a))
                .max(part(&Amount::Greatest(Stat::ManaValue, b)));
        } else if most_in_an_opponents_hand(amount) {
            return self.most_cards_in_an_opponents_hand(you, Some(slot));
        }
        let zone = self.object(slot).zone();
        if zone == Zone::Graveyard
            && let Some(left) = self.graveyards_without(t, slot, amount, you, words)
        {
            return left;
        }
        let counted = self.defined(t, slot, amount, you, words);
        if let Amount::Count(objects) = *amount
            && self.counts_itself(t, (slot, zone), objects, you, words)
        {
            counted.saturating_sub(1)
        } else {
            counted
        }
    }

    /// Whether the number of `objects`, cards in hands, in graveyards or in exile, includes the
    /// card in `slot`, which is in `zone`.
    fn counts_itself(
        &self,
        t: &GameTable,
        (slot, zone): (L::Slot, Zone),
        objects: &Objects,
        you: Option<Seat>,
        words: &Words,
    ) -> bool {
        let owner = self.object(slot).owner();
        if zone == Zone::Hand {
            HandScope::of(objects).is_some_and(|scope| match scope {
                HandScope::All => true,
                HandScope::Controller => you.is_some_and(|you| self.holds(you, slot)),
                HandScope::Opponents => you.is_some_and(|you| !self.holds(you, slot)),
                HandScope::Chosen | HandScope::AttachedController => false,
            })
        } else if zone == Zone::Graveyard {
            graveyard_cards(objects).is_some_and(|(scope, filter)| {
                self.is_in_graveyards(slot, scope, you)
                    && (filter == Filter::Any || self.passes_printed(t, slot, filter, words))
            })
        } else if zone != Zone::Exile || owner.is_none() || owner != you {
            false
        } else if foretold_you_own(objects) {
            self.is_foretold(slot)
        } else {
            exiled_you_own(objects).is_some_and(|quality| {
                quality == Filter::Any
                    || !self.object(slot).face().is_face_down()
                        && self.passes_printed(t, slot, quality, words)
            })
        }
    }

    /// The cards in the graveyards that `scope` names for `you` that pass `filter`, without the
    /// card in `slot`, wherever it is.
    #[cold]
    #[inline(never)]
    pub fn other_graveyard_cards_passing(
        &self,
        t: &GameTable,
        slot: L::Slot,
        (scope, filter): (GraveyardScope, Filter),
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        let object = self.object(slot);
        let counts_itself = object.zone() == Zone::Graveyard
            && !object.is_token()
            && self.is_in_graveyards(slot, scope, you)
            && (filter == Filter::Any || self.passes_printed(t, slot, filter, words));
        self.graveyard_cards_passing(t, scope, you, filter, words)
            .saturating_sub(counts_itself.into())
    }

    /// Whether the card in `slot` is in one of the graveyards that `scope` names for `you`.
    fn is_in_graveyards(&self, slot: L::Slot, scope: GraveyardScope, you: Option<Seat>) -> bool {
        (self.graveyard_owners(scope, you).in_seat_order())
            .any(|seat| self.graveyard(seat).contains(&slot))
    }

    /// The number of card types, or the greatest mana value, among the cards in graveyards that
    /// `amount` reads, without the card in `slot`, which is in one. None for another amount.
    fn graveyards_without(
        &self,
        t: &GameTable,
        slot: L::Slot,
        amount: &Amount,
        you: Option<Seat>,
        words: &Words,
    ) -> Option<usize> {
        let others = |scope| {
            (self.graveyard_owners(scope, you).in_seat_order())
                .flat_map(|seat| self.graveyard(seat).iter().copied())
                .filter(move |&card| card != slot && !self.object(card).is_token())
        };
        if let Amount::Distinct(Quality::CardType, objects) = amount {
            let types = others(GraveyardScope::of(objects)?).fold(Types::NONE, |types, card| {
                types.union(self.types_without_reach(t, card))
            });
            usize::try_from(types.0.count_ones()).ok()
        } else if let Amount::Greatest(Stat::ManaValue, objects) = amount {
            let (scope, filter) = graveyard_cards(objects)?;
            let greatest = others(scope)
                .filter(|&card| {
                    filter == Filter::Any || self.passes_printed(t, card, filter, words)
                })
                .map(|card| self.mana_value(t, card))
                .max();
            usize::try_from(greatest.unwrap_or(0)).ok()
        } else {
            None
        }
    }
}
