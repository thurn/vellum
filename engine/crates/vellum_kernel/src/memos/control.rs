//! The controller the layer results last gave each permanent, where a static ability made it
//! other than the permanent's base controller, each battle's protector, and the player whose ability
//! exiled a card.
//! Implements: none. Stores the controllers and protectors the rules compare and choose.

use super::{Bitboard, Full, Kinds, Layout, Memo, Queue, Seat, State, Zone};
use crate::object::Flag;

impl<L: Layout> State<L> {
    /// Finds each permanent whose controller in the current layer results differs from the
    /// controller the last call found ([`Memo::ControlledBy`], or its base controller
    /// without one), and marks it as not continuously controlled since its controller's most
    /// recent turn began (see [CR 302.6]): "A creature's activated ability with the tap symbol
    /// or the untap symbol in its activation cost can't be activated unless the creature has
    /// been under its controller's control continuously since their most recent turn began. A
    /// creature can't attack unless it has been under its controller's control continuously
    /// since their most recent turn began."
    ///
    /// A control change by a resolving spell or ability marks the permanent as it begins. One
    /// by a static ability has no such moment: Control Magic's begins as the Aura enters
    /// attached and ends as it leaves, and either shows only in the layer results. The rules
    /// call this at each state-based action check, in a game with a card whose static
    /// ability changes control or whose ability triggers on a control change. The results must be current. No event: the mark is part of the control
    /// change.
    ///
    /// # Errors
    ///
    /// [`Full`] if the memo store had no room for a permanent's new controller.
    ///
    /// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
    pub fn note_control_changes(&mut self) -> Result<(), Full> {
        let mut noted = Ok(());
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            let now = self.controller(slot);
            let base = self.base_controller_at(i);
            let seen = self.controlled_by(slot).unwrap_or(base);
            if now == seen {
                continue;
            }
            self.object_mut(slot).flags.set(Flag::SummoningSick, true);
            if seen != base {
                let done = self
                    .memos
                    .end(|e| !(e.slot == slot && matches!(e.memo, Memo::ControlledBy(_))));
                self.settle_ended(done);
            }
            if now != base {
                noted = noted.and(self.remember(slot, Memo::ControlledBy(now)));
            }
        }
        noted
    }

    /// The permanents whose controller in the current layer results differs from the one the
    /// last [`State::note_control_changes`] found, each with that earlier controller, in
    /// battlefield order. The rules read them before they note the changes, to match the
    /// abilities that trigger on one.
    pub fn control_changes(&self) -> impl Iterator<Item = (L::Slot, Seat)> + '_ {
        (0..self.battlefield.len()).filter_map(|i| {
            let slot = self.battlefield.as_slice()[i];
            let seen = self
                .controlled_by(slot)
                .unwrap_or_else(|| self.base_controller_at(i));
            (self.controller(slot) != seen).then_some((slot, seen))
        })
    }

    /// The controller the layer results last gave the permanent in `slot`, if that is not its
    /// base controller. With none in the game, one AND.
    #[inline]
    fn controlled_by(&self, slot: L::Slot) -> Option<Seat> {
        let by = |memo| {
            if let Memo::ControlledBy(player) = memo {
                Some(player)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CONTROLLED_BY, slot, by)
    }

    /// The player designated as the battle's protector ([`Memo::Protector`]), if any (see
    /// CR 310.9). With no battle in the game, one AND.
    #[inline]
    pub fn protector(&self, slot: L::Slot) -> Option<Seat> {
        let by = |memo| {
            if let Memo::Protector(player) = memo {
                Some(player)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CONTROLLED_BY, slot, by)
    }

    /// Makes `player` the battle's protector, its only one (see CR 310.9f): "A battle can have
    /// only one protector at a time. A battle's protector stops being its protector if another
    /// player becomes its protector."
    ///
    /// # Errors
    ///
    /// [`Full`] if the memo store had no room for a first protector.
    pub fn set_protector(&mut self, slot: L::Slot, player: Seat) -> Result<(), Full> {
        if self.protector(slot).is_some() {
            let done = self
                .memos
                .end(|e| !(e.slot == slot && matches!(e.memo, Memo::Protector(_))));
            self.settle_ended(done);
        }
        self.remember(slot, Memo::Protector(player))
    }
}

impl<L: Layout> State<L> {
    /// Has each card in exile of `cards`, just exiled by an ability that `by` controls, remember that
    /// ([`Memo::ExiledBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_exiler(&mut self, cards: Bitboard<L::Slot>, by: Seat) -> Result<(), Full> {
        for slot in cards.iter() {
            if self.object(slot).zone() == Zone::Exile {
                self.remember(slot, Memo::ExiledBy(by))?;
            }
        }
        Ok(())
    }

    /// Has each card in exile of `cards`, which `player` has just exiled, remember that until the turn
    /// ends ([`Memo::ExiledThisTurnBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_exiled_this_turn(
        &mut self,
        cards: Bitboard<L::Slot>,
        player: Seat,
    ) -> Result<(), Full> {
        for slot in cards.iter() {
            if self.object(slot).zone() == Zone::Exile {
                self.remember(slot, Memo::ExiledThisTurnBy(player))?;
            }
        }
        Ok(())
    }

    /// Whether `player` exiled the card in `slot`, still in exile, this turn
    /// ([`State::note_exiled_this_turn`]).
    pub fn exiled_this_turn_by(&self, slot: L::Slot, player: Seat) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::ExiledThisTurnBy(player))
    }

    /// Has each card in exile of `cards`, just exiled by a spell or ability that `by` controls,
    /// remember that ([`Memo::MadeExiledBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_who_exiled(&mut self, cards: Bitboard<L::Slot>, by: Seat) -> Result<(), Full> {
        for slot in cards.iter() {
            if self.object(slot).zone() == Zone::Exile {
                self.remember(slot, Memo::MadeExiledBy(by))?;
            }
        }
        Ok(())
    }

    /// Has the permanent in `slot` remember that an effect of a spell or ability that `by` controls
    /// exiles it instead of its leaving some other way ([`Memo::ExilesInsteadFor`]), in place of what an
    /// earlier such effect had it remember. It forgets it as it leaves.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_who_exiles_instead(&mut self, slot: L::Slot, by: Seat) -> Result<(), Full> {
        let done = self
            .memos
            .end(|e| !(e.slot == slot && matches!(e.memo, Memo::ExilesInsteadFor(_))));
        self.settle_ended(done);
        self.remember(slot, Memo::ExilesInsteadFor(by))
    }

    /// The player whose spell or ability exiles the permanent in `slot` instead of its leaving some
    /// other way ([`State::note_who_exiles_instead`]), if one was noted.
    pub fn exiles_instead_for(&self, slot: L::Slot) -> Option<Seat> {
        (self.players().in_seat_order()).find(|&player| {
            (self.memos).has(Kinds::CONTROLLED_BY, slot, Memo::ExilesInsteadFor(player))
        })
    }

    /// Whether a spell or ability that `player` controlled exiled the card in `slot`.
    pub fn made_exiled_by(&self, slot: L::Slot, player: Seat) -> bool {
        self.memos
            .has(Kinds::CONTROLLED_BY, slot, Memo::MadeExiledBy(player))
    }

    /// Whether an ability that `player` controlled exiled the card in `slot`.
    pub fn exiled_by_ability_of(&self, slot: L::Slot, player: Seat) -> bool {
        self.memos
            .has(Kinds::CONTROLLED_BY, slot, Memo::ExiledBy(player))
    }

    /// Has each card in a graveyard of `cards`, which `player` just put there while surveilling,
    /// remember it until the turn ends or it leaves the graveyard ([`Memo::SurveilledBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_surveilled_this_turn(
        &mut self,
        cards: Bitboard<L::Slot>,
        player: Seat,
    ) -> Result<(), Full> {
        for slot in cards.iter() {
            if self.object(slot).zone() == Zone::Graveyard {
                self.remember(slot, Memo::SurveilledBy(player))?;
            }
        }
        Ok(())
    }

    /// Whether `player` put the card in `slot`, still in a graveyard, there while surveilling this
    /// turn ([`State::note_surveilled_this_turn`]).
    #[inline]
    pub fn surveilled_this_turn_by(&self, slot: L::Slot, player: Seat) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::SurveilledBy(player))
    }

    /// Has each card of `cards`, which a player just milled, that is now in a graveyard remember it
    /// until the turn ends or it leaves the graveyard ([`Memo::MilledThisTurn`]). A card that a
    /// replacement effect moved elsewhere remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_milled_this_turn(&mut self, cards: Bitboard<L::Slot>) -> Result<(), Full> {
        for slot in cards.iter() {
            if self.object(slot).zone() == Zone::Graveyard {
                self.remember(slot, Memo::MilledThisTurn)?;
            }
        }
        Ok(())
    }

    /// Whether the card in `slot` matches `arrival` for `you`
    /// ([`vellum_card::Filter::GraveArrival`]).
    #[inline]
    pub fn graveyard_arrival_matches(
        &self,
        slot: L::Slot,
        you: Seat,
        arrival: vellum_card::GraveArrival,
    ) -> bool {
        if self.object(slot).zone() != Zone::Graveyard {
            return false;
        }
        match arrival {
            vellum_card::GraveArrival::Surveilled => self.surveilled_this_turn_by(slot, you),
            vellum_card::GraveArrival::Milled => {
                (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::MilledThisTurn)
            }
            vellum_card::GraveArrival::DiscardedOrFromLibrary => {
                self.discarded_this_turn_by(slot).is_some()
                    || self.put_into_graveyard_this_turn(slot, Some(Zone::Library))
            }
        }
    }
}
