//! What the instructions to discard of a resolution keep for the instructions after them
//! ([`vellum_card::Objects::Discarded`]), and the number of them that
//! [`vellum_card::Effect::WithSavedCount`] keeps across instructions that would lose it.
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use vellum_card::{Amount, Effect};

use super::Run;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::Outcome;
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;

impl<L: Layout> Run<'_, '_, L> {
    /// Runs `discarding`, an instruction to discard, and in a game with a card that reads it keeps
    /// what it discarded, where each card is after it, with the player whose hand each left
    /// ([`Objects::Discarded`], [`Objects::DiscardedBy`]). The hands are read before the
    /// instruction because a card in a shared graveyard has no owner to tell who discarded it.
    ///
    /// [`Objects::Discarded`]: vellum_card::Objects::Discarded
    /// [`Objects::DiscardedBy`]: vellum_card::Objects::DiscardedBy
    pub(crate) fn noting_discards(
        &mut self,
        discarding: impl FnOnce(&mut Self) -> Result<Outcome<L>, Stop>,
    ) -> Result<Outcome<L>, Stop> {
        if !self.game.table.can(Capability::ReadsKeptObjects) {
            return discarding(self);
        }
        let hands = self.hands();
        let outcome = discarding(self)?;
        self.keep_discarded(&hands, outcome.objects);
        Ok(outcome)
    }

    /// The cards in each player's hand.
    #[cold]
    #[inline(never)]
    fn hands(&self) -> [Bitboard<L::Slot>; Seat::MAX] {
        let s = &*self.game.state;
        let mut hands = [Bitboard::EMPTY; Seat::MAX];
        for player in s.players_in_turn_order(s.players()) {
            hands[player as usize] = s.zone(ZoneKey::Of(player, Zone::Hand));
        }
        hands
    }

    /// Keeps `discarded`, each a card of one of `hands` before it was discarded, where they are
    /// now.
    #[cold]
    #[inline(never)]
    fn keep_discarded(
        &mut self,
        hands: &[Bitboard<L::Slot>; Seat::MAX],
        discarded: Bitboard<L::Slot>,
    ) {
        let s = &*self.game.state;
        self.registers.discarded.clear();
        for player in s.players_in_turn_order(s.players()) {
            for slot in (discarded & hands[player as usize]).sorted(|slot| slot) {
                self.registers.discarded.push((player, s.object_ref(slot)));
            }
        }
    }

    /// Carries out `body` with `count`, found now, as what [`Amount::Carried`] reads in it
    /// (see CR 608.2h). A paused resolution runs again from its start with the same answers,
    /// so it finds the same number, and a `body` inside another puts the outer number back.
    #[cold]
    #[inline(never)]
    pub(super) fn with_saved_count(
        &mut self,
        count: &'static Amount,
        body: &'static Effect,
    ) -> Result<Outcome<L>, Stop> {
        let count = self.scene().amount(*count)?;
        let outer = self.registers.saved_count.replace(count);
        let done = self.carry_out(body);
        self.registers.saved_count = outer;
        done?;
        Ok(self.registers.outcome)
    }
}
