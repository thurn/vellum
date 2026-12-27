//! The sideboard cards that an effect lets their owner play from outside the game.
//!
//! Each is an object in [`Zone::Outside`], in a pool slot, so that the player can be offered its cast
//! or land play as for any other card. It is still outside the game and still one of
//! [`State::sideboard`]'s cards until it is played, and its slot is free again once no permission to
//! play it is left.
//!
//! Implements: none. A card enters the game as [`State::prepare_sideboard_card`] says (see CR 400.11b).

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId as _};
use crate::layout::Layout;
use crate::object::Object;
use crate::state::{Pending, State, Zone};
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Gives each card that `player` owns outside the game an object in [`Zone::Outside`], if it has
    /// none yet, and names them all. None in a subgame, which offers no sideboard card.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when no pool slot is free.
    #[cold]
    #[inline(never)]
    pub fn offer_sideboard(
        &mut self,
        table: &GameTable,
        player: Seat,
    ) -> Result<Bitboard<L::Slot>, Full> {
        self.offer_from_sideboard(table, player, &|_| true)
    }

    /// [`State::offer_sideboard`] of the cards that `accepts` alone. The others get no object.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when no pool slot is free.
    #[cold]
    #[inline(never)]
    pub fn offer_from_sideboard(
        &mut self,
        table: &GameTable,
        player: Seat,
        accepts: &dyn Fn(L::Card) -> bool,
    ) -> Result<Bitboard<L::Slot>, Full> {
        let mut offered = self.offered_sideboard(player);
        offered = offered.filter(|slot| accepts(self.object(slot).card));
        let mut held: Vec<L::Card> = offered.iter().map(|slot| self.object(slot).card).collect();
        let owned: Vec<L::Card> = self
            .sideboard(table, player)
            .map(|(_, card)| card)
            .filter(|&card| accepts(card))
            .collect();
        for card in owned {
            if let Some(at) = held.iter().position(|&other| other == card) {
                held.swap_remove(at);
            } else {
                offered.insert(self.new_sideboard_object(card, player, Zone::Outside)?);
            }
        }
        Ok(offered)
    }

    /// The cards of `player` outside the game that have an object ([`State::offer_sideboard`]).
    pub fn offered_sideboard(&self, player: Seat) -> Bitboard<L::Slot> {
        L::Slot::pool()
            .filter(|&slot| {
                let object = self.object(slot);
                object.zone == Zone::Outside && object.owner == Some(player)
            })
            .collect()
    }

    /// Notes that the offered card in `slot` enters the game, as its owner begins to play it: one
    /// occurrence of it in their list is outside the game no more. Of several, one that is no
    /// companion goes first, so that a revealed companion stays outside.
    #[cold]
    #[inline(never)]
    pub fn admit_offered(&mut self, table: &GameTable, slot: L::Slot) {
        let (card, owner) = (self.object(slot).card, self.object(slot).owner);
        let Some(player) = owner else {
            return;
        };
        let companion = self.companion(table, player).map(|(index, _)| index);
        let index = self
            .sideboard(table, player)
            .filter(|&(_, other)| other == card)
            .map(|(index, _)| index)
            .max_by_key(|&index| Some(index) != companion);
        if let Some(index) = index {
            self.sideboard_taken.taken[player.index()] |= 1 << index;
        }
    }

    /// Frees the slots of the offered cards that no permission lets anyone play any more. They are
    /// outside the game as they were.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when a slot's incarnation is exhausted.
    #[cold]
    #[inline(never)]
    pub fn withdraw_offered(&mut self) -> Result<(), Full> {
        for slot in L::Slot::pool() {
            if self.object(slot).zone == Zone::Outside
                && !(self.cast_permissions()).any(|p| p.card == self.object_ref(slot))
            {
                self.cease_to_exist(slot)?;
            }
        }
        Ok(())
    }

    /// Frees the slot of one offered `card` of `player`, which enters the game another way.
    pub(super) fn withdraw_one(&mut self, player: Seat, card: L::Card) -> Result<(), Full> {
        let offered = L::Slot::pool().find(|&slot| {
            let object = self.object(slot);
            object.zone == Zone::Outside && object.owner == Some(player) && object.card == card
        });
        offered.map_or(Ok(()), |slot| self.cease_to_exist(slot))
    }

    /// Puts a new object for the sideboard card `card` of `player` in a free pool slot, in `zone`.
    pub(super) fn new_sideboard_object(
        &mut self,
        card: L::Card,
        player: Seat,
        zone: Zone,
    ) -> Result<L::Slot, Full> {
        let slot = L::Slot::pool()
            .find(|&slot| {
                let object = self.object(slot);
                object.zone == Zone::Nowhere && object.incarnation < u16::MAX
            })
            .ok_or(Full::here())?;
        let incarnation = self.object(slot).incarnation;
        *self.object_mut(slot) = Object {
            card,
            owner: Some(player),
            base_controller: player,
            incarnation,
            zone,
            ..Object::EMPTY
        };
        if zone == Zone::Outside {
            // The sideboard lists are public, so every player knows what may be played.
            for player in self.seated().in_seat_order() {
                self.knowledge[player.index()].insert(slot);
            }
        }
        Ok(slot)
    }

    /// Whether the offered card in `slot` is a land being played, about which its owner is asked
    /// something before it moves ("you may pay 2 life"). It is counted among the cards that entered
    /// the game already ([`State::admit_offered`]), unlike the cards that are only offered.
    pub(super) fn enters_from_outside(&self, slot: L::Slot) -> bool {
        matches!(
            self.pending(),
            Pending::EnterPayingLife { slot: entering, .. }
                | Pending::EnterPaying { slot: entering, .. }
                | Pending::EnterChoosing { slot: entering, .. }
                | Pending::EnterCopying { slot: entering, .. } if *entering == slot
        )
    }

    /// Frees the slots of every offered card of `player`, who has left the game (see CR 800.4a).
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when a slot's incarnation is exhausted.
    #[cold]
    #[inline(never)]
    pub fn withdraw_offered_of(&mut self, player: Seat) -> Result<(), Full> {
        for slot in self.offered_sideboard(player).iter() {
            self.cease_to_exist(slot)?;
        }
        Ok(())
    }
}
