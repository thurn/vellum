//! Whom a permanent attacked in the last two combats of a player's turns: "an opponent ... that this
//! creature didn't attack during your last combat". And in which of a player's last two turns it
//! attacked: "if it attacked during your last turn".
//!
//! Implements: none. Stores what the combat rules of `vellum_rules` note of each declared attacker.

use super::{Kinds, Memo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;

/// The player a permanent attacked in the current combat of one player's turns, or in the latest
/// if none is under way, and the one it attacked in the combat before that. Each takes four bits, a
/// seat plus one, or zero for nobody: a creature is declared once in a combat, attacking one player
/// at most (see CR 508.1b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RecentAttacks(u8);

const _: () = assert!(Seat::MAX < 0xf);

impl RecentAttacks {
    /// An attack on `player` in the current combat, and nobody attacked in the one before.
    pub const fn on(player: Seat) -> Self {
        RecentAttacks(player.get() + 1)
    }

    /// The same, with `player` attacked in the current combat.
    const fn now_on(self, player: Seat) -> Self {
        RecentAttacks(self.0 & 0xf0 | (player.get() + 1))
    }

    /// As a new combat begins, in which nobody has been attacked yet.
    const fn a_combat_later(self) -> Self {
        RecentAttacks(self.0 << 4)
    }

    /// The player attacked in the combat before the current one.
    fn before(self) -> Option<Seat> {
        (self.0 >> 4).checked_sub(1).and_then(Seat::try_new)
    }

    /// Whether nobody was attacked in either.
    pub(super) const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl<L: Layout> State<L> {
    /// Has every permanent that remembers whom it attacked in the active player's combats
    /// ([`Memo::RecentAttacks`]) count what it attacked in the last one as before this one, as a
    /// combat phase of that player's turn begins. An additional combat phase is a combat of its
    /// own (see CR 500.8), and one that is skipped never begins (see CR 500.11).
    #[cold]
    #[inline(never)]
    pub fn begin_remembered_combat(&mut self) {
        let active = self.turn_team(self.turn.active());
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::RecentAttacks(by, attacked) = &mut e.memo
                && active.contains(*by)
            {
                *attacked = attacked.a_combat_later();
            }
        }
        let done = self
            .memos
            .end(|e| !matches!(e.memo, Memo::RecentAttacks(_, attacked) if attacked.is_empty()));
        self.settle_ended(done);
    }

    /// Has the permanent in `slot` remember that the active player declared it as an attacker
    /// attacking `player` this combat.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_attack_on(&mut self, slot: L::Slot, player: Seat) -> Result<(), Full> {
        let active = self.turn.active();
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::RecentAttacks(by, attacked) = &mut e.memo
                && *by == active
            {
                *attacked = attacked.now_on(player);
                return Ok(());
            }
        }
        self.remember(slot, Memo::RecentAttacks(active, RecentAttacks::on(player)))
    }

    /// The player whom the permanent in `slot` attacked during the last combat of the turns of
    /// `you`, before the current one, if it was declared as an attacker attacking a player then
    /// and is still the same object (see CR 400.7). Read during a combat of that player's turn.
    pub fn attacked_last_combat(&self, slot: L::Slot, you: Seat) -> Option<Seat> {
        self.memos.find(Kinds::COMBAT_BAND, slot, |memo| {
            if let Memo::RecentAttacks(by, attacked) = memo
                && by == you
            {
                attacked.before()
            } else {
                None
            }
        })
    }
}

/// Whether a permanent attacked in the latest turn of one player that has begun, and in the turn of
/// that player before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TurnsAttacked(u8);

impl TurnsAttacked {
    /// The bit of the latest turn of the player that has begun.
    const LATEST: u8 = 1;
    /// The bit of the turn before it.
    const BEFORE: u8 = 1 << 1;

    /// Whether it attacked in neither.
    pub(super) const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The same, as a new turn of the player begins, in which it has not attacked yet.
    const fn a_turn_later(self) -> Self {
        TurnsAttacked((self.0 & Self::LATEST) << 1)
    }
}

impl<L: Layout> State<L> {
    /// Has every permanent that remembers in which of the active player's turns it attacked
    /// ([`Memo::TurnsAttacked`]) count the latest one as the turn before this one, as a turn of that
    /// player begins. A turn that is skipped never begins, and an extra turn is a turn like others
    /// (see CR 500.7).
    #[cold]
    #[inline(never)]
    pub(crate) fn begin_remembered_turn(&mut self) {
        let active = self.turn_team(self.turn.active());
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::TurnsAttacked(by, turns) = &mut e.memo
                && active.contains(*by)
            {
                *turns = turns.a_turn_later();
            }
        }
        let done = (self.memos)
            .end(|e| !matches!(e.memo, Memo::TurnsAttacked(_, turns) if turns.is_empty()));
        self.settle_ended(done);
    }

    /// Has the permanent in `slot` remember that the active player declared it as an attacker this
    /// turn.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_attack_this_turn(&mut self, slot: L::Slot) -> Result<(), Full> {
        let active = self.turn.active();
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::TurnsAttacked(by, turns) = &mut e.memo
                && *by == active
            {
                turns.0 |= TurnsAttacked::LATEST;
                return Ok(());
            }
        }
        let turns = TurnsAttacked(TurnsAttacked::LATEST);
        self.remember(slot, Memo::TurnsAttacked(active, turns))
    }

    /// Whether `you` declared the permanent in `slot` as an attacker during your last turn, the latest
    /// one that has ended, and it is still the same object (see CR 400.7,
    /// [`vellum_card::Filter::AttackedDuringYourLastTurn`]).
    pub fn attacked_last_turn_of(&self, slot: L::Slot, you: Seat) -> bool {
        let last = if self.is_active(you) {
            TurnsAttacked::BEFORE
        } else {
            TurnsAttacked::LATEST
        };
        self.memos
            .find(Kinds::COMBAT_BAND, slot, |memo| {
                matches!(memo, Memo::TurnsAttacked(by, turns) if by == you && turns.0 & last != 0)
                    .then_some(())
            })
            .is_some()
    }
}
