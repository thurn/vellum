//! What the instructions to discard of a resolution keep for the instructions after them
//! ([`vellum_card::Objects::Discarded`]), and the number of them that
//! [`vellum_card::Effect::WithSavedCount`] keeps across instructions that would lose it.
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use vellum_card::{Amount, Effect};

use super::Run;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Outcome;
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;
use vellum_kernel::Number;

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
        let outer = self.game.sink.revealed_discards.replace(Vec::new());
        let result = discarding(self);
        let revealed = std::mem::replace(&mut self.game.sink.revealed_discards, outer);
        let outcome = result?;
        self.registers.revealed_discards = revealed.unwrap_or_default();
        self.keep_discarded(&hands, outcome.objects)?;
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
    /// now, and adds to how many each player has discarded in this resolution
    /// ([`Amount::DiscardedThisWayBy`]). A card that a replacement effect sent elsewhere was
    /// still discarded (see CR 701.9a: "To discard a card, move it from its owner’s hand to that
    /// player’s graveyard.").
    #[cold]
    #[inline(never)]
    fn keep_discarded(
        &mut self,
        hands: &[Bitboard<L::Slot>; Seat::MAX],
        discarded: Bitboard<L::Slot>,
    ) -> Result<(), Stop> {
        let s = &*self.game.state;
        self.registers.discarded.clear();
        for player in s.players_in_turn_order(s.players()) {
            for slot in s
                .unstacked(discarded & hands[player as usize])
                .sorted(|slot| slot)
            {
                // Only a public destination can be found by later instructions (see CR 400.7j).
                if s.object(slot).zone().is_public() {
                    self.registers.discarded.push((player, s.object_ref(slot)));
                }
                let count = &mut self.registers.discard_counts[player.index()];
                *count = count
                    .checked_add(L::Count::from(1_u8))
                    .ok_or(Full::here())?;
            }
        }
        Ok(())
    }

    /// Carries out `body` with `count`, found now, as what [`Amount::Carried`] reads in it
    /// (see CR 608.2h). A paused resolution runs again from its start with the same answers,
    /// so it finds the same number, and a `body` inside another puts the outer number back.
    ///
    /// The number keeps its sign, so that setting a power to it can set a negative one
    /// (see [CR 107.1b](https://yawgatog.com/resources/magic-rules/#R1071b)): "zero is used
    /// instead, unless that effect doubles, triples, or sets to a specific value a player’s
    /// life total or the power and/or toughness of a creature or creature card." Whatever
    /// else reads it takes a negative number as zero.
    #[cold]
    #[inline(never)]
    pub(super) fn with_saved_count(
        &mut self,
        count: &'static Amount,
        body: &'static Effect,
    ) -> Result<Outcome<L>, Stop> {
        let count = self.scene().value(*count)?;
        let outer = self.registers.saved_count.replace(count);
        let done = self.carry_out(body);
        self.registers.saved_count = outer;
        done?;
        Ok(self.registers.outcome)
    }
}
