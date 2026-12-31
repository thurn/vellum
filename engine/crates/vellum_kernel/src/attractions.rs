//! The Attraction decks of a game: dealing them, the pile each player keeps of the Attractions
//! that left play, and the lights of each printing (see [CR 718]).
//!
//! An Attraction card starts the game face down in the command zone, in a slot after its owner's
//! library and commanders. Each printing that a player brings has a game index of its own
//! ([`GameTable::attraction_print`]), though several share a definition, because the printing
//! decides which numbers are lit. So the lights follow the card through every shuffle and zone
//! change, and a copy of an Attraction has them too, with nothing stored beside the card.
//!
//! What no copy has is the card back. [`Memo::Attraction`] is on every card with an Astrotorium
//! back and on nothing else, and says where the card is kept ([`AttractionPlace`]). It survives a
//! zone change, unlike every other memo.
//!
//! A game with an Attraction deck is never dealt in [`crate::Small`] ([`Misfit::Supplements`]),
//! which has no command zone, so no other game pays for one.
//!
//! Implements: CR 718.1, CR 718.2
//!
//! [CR 718]: https://yawgatog.com/resources/magic-rules/#R718

use vellum_card::{Lights, Zone};

use crate::bitboard::Bitboard;
use crate::fit::Misfit;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::Layout;
use crate::memos::Memo;
use crate::object::Object;
use crate::rng::SplitMix64;
use crate::state::State;
use crate::table::GameTable;

/// Where a card with an Astrotorium back is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttractionPlace {
    /// Face down in its owner's Attraction deck. The number orders the deck: the lowest is on
    /// top. It is public, as a card's place in a library is, and says nothing of what the card is.
    Deck(u8),
    /// Out of the deck: on the battlefield, in exile, or under a merged permanent.
    Opened,
    /// Face up in the command zone, in its owner's pile that is "informally referred to as that
    /// player's “junkyard.”" (see [CR 718.6a]).
    ///
    /// [CR 718.6a]: https://yawgatog.com/resources/magic-rules/#R7186a
    Junkyard,
}

impl<L: Layout> State<L> {
    /// Whether the card in `slot` has an Astrotorium back ([CR 718.1]): "Each Attraction has an
    /// “Astrotorium” card back rather than a traditional Magic card back". A token or another card
    /// that is a copy of an Attraction does not.
    ///
    /// [CR 718.1]: https://yawgatog.com/resources/magic-rules/#R7181
    #[inline]
    pub fn is_attraction_card(&self, slot: L::Slot) -> bool {
        self.attraction_place(slot).is_some()
    }

    /// Whether the card in `slot` is face down in an Attraction deck.
    #[inline]
    pub fn in_attraction_deck(&self, slot: L::Slot) -> bool {
        matches!(self.attraction_place(slot), Some(AttractionPlace::Deck(_)))
    }

    /// Whether the card in `slot` is in its owner's face-up pile in the command zone.
    #[inline]
    pub fn in_junkyard(&self, slot: L::Slot) -> bool {
        self.attraction_place(slot) == Some(AttractionPlace::Junkyard)
    }

    /// The numbers lit up on the object in `slot`: those of the printing whose copiable values it
    /// has, so a copy of an Attraction has them too. None for any other object.
    pub fn attraction_lights(&self, t: &GameTable, slot: L::Slot) -> Lights {
        if !t.has_attractions() {
            return Lights::NONE;
        }
        t.attraction_lights(self.copiable(slot).record(t).0)
    }

    /// `player`'s Attraction deck, from the top down.
    pub fn attraction_deck(&self, player: Seat) -> Vec<L::Slot> {
        let mut deck: Vec<(u8, L::Slot)> = self
            .attraction_places()
            .filter(|&(slot, _)| self.object(slot).owner() == Some(player))
            .filter_map(|(slot, place)| match place {
                AttractionPlace::Deck(position) => Some((position, slot)),
                AttractionPlace::Opened | AttractionPlace::Junkyard => None,
            })
            .collect();
        deck.sort_unstable();
        deck.into_iter().map(|(_, slot)| slot).collect()
    }

    /// `player`'s pile of Attractions that were put into the command zone, the latest last
    /// (see [CR 718.6a]): "Each card owned by the same player that has been put in the command zone
    /// this way is kept in a single face-up pile separate from any player’s Attraction deck."
    ///
    /// [CR 718.6a]: https://yawgatog.com/resources/magic-rules/#R7186a
    pub fn junkyard(&self, player: Seat) -> Vec<L::Slot> {
        self.attraction_places()
            .filter(|&(slot, place)| {
                place == AttractionPlace::Junkyard && self.object(slot).owner() == Some(player)
            })
            .map(|(slot, _)| slot)
            .collect()
    }

    /// The slot of each card of `player`'s Attraction deck as the game is dealt: those after
    /// their library and commanders.
    fn attraction_slots(t: &GameTable, player: Seat) -> impl Iterator<Item = L::Slot> + use<L> {
        let first = t.deck_len(player) + t.commander::<L::Card>(player).len();
        (first..first + t.attraction_count(player)).map(move |i| L::Slot::deck(player, i))
    }

    /// Puts each player's Attraction deck into the command zone as the game is dealt
    /// ([CR 718.2]): "a player who chooses to play with Attraction cards begins the game with a
    /// supplementary Attraction deck that exists in the command zone." Each is shuffled
    /// (see [CR 103.3a]): "each supplementary deck’s owner shuffles it so the cards are in a random
    /// order." No player knows a card of it. A player without one draws no random number.
    ///
    /// [CR 718.2]: https://yawgatog.com/resources/magic-rules/#R7182
    /// [CR 103.3a]: https://yawgatog.com/resources/magic-rules/#R1033a
    #[cold]
    #[inline(never)]
    pub(crate) fn deal_attractions(&mut self, t: &GameTable) -> Result<(), Full> {
        for player in self.seated().in_seat_order() {
            let mut cards: Vec<L::Card> = t.attraction_deck(player).collect();
            if cards.is_empty() {
                continue;
            }
            self.rng.shuffle.shuffle(&mut cards);
            let slots = Self::attraction_slots(t, player);
            for (position, (slot, card)) in slots.zip(cards).enumerate() {
                self.put_in_attraction_deck(slot, card, player, position)?;
            }
        }
        Ok(())
    }

    /// Puts `card` face down into the Attraction deck of `player`, `position` cards from its top.
    fn put_in_attraction_deck(
        &mut self,
        slot: L::Slot,
        card: L::Card,
        player: Seat,
        position: usize,
    ) -> Result<(), Full> {
        let position = u8::try_from(position).map_err(|_| Full::here())?;
        *self.object_mut(slot) = Object {
            card,
            zone: Zone::Command,
            owner: Some(player),
            base_controller: player,
            ..Object::EMPTY
        };
        self.remember(slot, Memo::Attraction(AttractionPlace::Deck(position)))
    }

    /// Puts the cards of each Attraction deck in the order that its list was submitted in, the
    /// first on top: a fixture's order rather than a game's.
    pub fn stack_attraction_decks(&mut self, t: &GameTable) {
        for player in self.seated().in_seat_order() {
            let deck = self.attraction_deck(player);
            for (slot, card) in deck.into_iter().zip(t.attraction_deck(player)) {
                self.object_mut(slot).card = card;
            }
        }
    }

    /// Deals the cards of each Attraction deck anew among its slots with `rng`, so that nobody
    /// knows its order. The cards in `seen` stay where they are: those a viewer knows because a
    /// paused resolution has opened them ([`State::keep_seen`]).
    pub(crate) fn redeal_attraction_decks(
        &mut self,
        seen: Bitboard<L::Slot>,
        rng: &mut SplitMix64,
    ) {
        for player in self.seated().in_seat_order() {
            let mut deck = self.attraction_deck(player);
            deck.retain(|&slot| !seen.contains(slot));
            let mut cards: Vec<L::Card> = deck.iter().map(|&slot| self.object(slot).card).collect();
            if cards.len() < 2 {
                continue;
            }
            rng.shuffle(&mut cards);
            for (slot, card) in deck.into_iter().zip(cards) {
                self.object_mut(slot).card = card;
            }
        }
    }

    /// Every player forgets the cards of each Attraction deck, as when a paused resolution that
    /// opened one is abandoned and the card never left the deck.
    pub fn forget_attraction_decks(&mut self) {
        if !self.has_attraction_cards() {
            return;
        }
        for player in self.seated().in_seat_order() {
            for slot in self.attraction_deck(player) {
                for seat in self.seated().in_seat_order() {
                    self.forget(seat, slot);
                }
            }
        }
    }

    /// Shuffles each Attraction deck as a subgame ends (see [CR 730.5a]): "each nontraditional card
    /// not in a supplementary deck that began the subgame in a supplementary deck is turned face
    /// down and put on the bottom of that deck. Then each player moves each of their
    /// supplementary decks from the subgame command zone to the main-game command zone and
    /// shuffles it." The suspended game never took them out of its decks, so only the shuffle is
    /// left. A game without one draws no random number.
    ///
    /// [CR 730.5a]: https://yawgatog.com/resources/magic-rules/#R7305a
    pub fn shuffle_attraction_decks(&mut self) {
        if self.has_attraction_cards() {
            let mut rng = self.rng.shuffle;
            self.redeal_attraction_decks(Bitboard::EMPTY, &mut rng);
            self.rng.shuffle = rng;
        }
    }

    /// Gives `subgame`, dealt from this game, its Attraction decks (see [CR 730.2a]): "each player
    /// moves each of their supplementary decks from the main-game command zone to the subgame
    /// command zone and shuffles it. (Face-up nontraditional cards remain in the main-game
    /// command zone.)"
    ///
    /// [CR 730.2a]: https://yawgatog.com/resources/magic-rules/#R7302a
    pub(crate) fn deal_subgame_attractions(&self, subgame: &mut Self) -> Result<(), Full> {
        if !self.has_attraction_cards() {
            return Ok(());
        }
        for player in self.players().in_seat_order() {
            for (position, slot) in self.attraction_deck(player).into_iter().enumerate() {
                subgame.put_in_attraction_deck(slot, self.object(slot).card, player, position)?;
            }
        }
        subgame.shuffle_attraction_decks();
        Ok(())
    }

    /// Puts the Attraction cards of this game into the game it restarts into, `next`: into their
    /// owners' decks, shuffled, wherever they were (see [CR 728.2]): "All Magic cards involved in the
    /// game that was restarted when it ended, including phased-out permanents and nontraditional
    /// Magic cards, are involved in the new game". One that the restarting effect exempts,
    /// `carried`, stays in exile (see CR 728.5), and those of a player who has left the game stay
    /// out of it.
    ///
    /// [CR 728.2]: https://yawgatog.com/resources/magic-rules/#R7282
    pub(crate) fn restart_attractions(
        &self,
        next: &mut Self,
        t: &GameTable,
        carried: Bitboard<L::Slot>,
    ) -> Result<(), Full> {
        for player in self.seated().in_seat_order() {
            let mut position = 0;
            for slot in Self::attraction_slots(t, player) {
                let previous = self.object(slot);
                let card = self.card_really_is(slot);
                if !self.players().contains(player) {
                    *next.object_mut(slot) = Object {
                        card,
                        owner: Some(player),
                        base_controller: player,
                        ..Object::EMPTY
                    };
                    continue;
                }
                // A card of the main game's that is not in the subgame being restarted.
                if !self.is_attraction_card(slot) {
                    continue;
                }
                next.put_in_attraction_deck(slot, card, player, position)?;
                if previous.zone == Zone::Exile && carried.contains(slot) {
                    next.object_mut(slot).zone = Zone::Exile;
                    next.zones.members[player.index()][Zone::Exile.index()].insert(slot);
                    next.set_attraction_place(slot, AttractionPlace::Opened);
                    for known in crate::players::seated_entries(next.seated(), &mut next.knowledge)
                    {
                        known.insert(slot);
                    }
                } else {
                    position += 1;
                }
            }
        }
        next.shuffle_attraction_decks();
        Ok(())
    }

    /// Another slot of the Attraction deck that `slot` is in which holds `card` and is not one of
    /// `settled`: the one to trade identities with as a recorded game is played again
    /// ([`crate::chance`]).
    pub(crate) fn attraction_partner(
        &self,
        slot: L::Slot,
        card: L::Card,
        settled: Bitboard<L::Slot>,
    ) -> Option<L::Slot> {
        self.attraction_deck(self.object(slot).pile_seat())
            .into_iter()
            .find(|&p| p != slot && !settled.contains(p) && self.object(p).card == card)
    }

    /// Whether layout `M` can hold the Attraction cards of this game: only one with a command zone.
    pub(crate) fn attractions_fit<M: Layout>(&self) -> Result<(), Misfit> {
        if !State::<M>::KEEPS_COMMAND_ZONE && self.has_attraction_cards() {
            return Err(Misfit::Supplements);
        }
        Ok(())
    }
}
