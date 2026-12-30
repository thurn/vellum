//! What a permanent has dealt damage to this game: "each opponent and planeswalker it has dealt damage
//! to this game".
//!
//! Implements: none. Stores what the damage rules of `vellum_rules` note as damage is dealt.

use super::{Kinds, LinkKind, Memo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::last_known::LastKnown;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Has the permanent in `source` remember that it dealt damage to `player`
    /// ([`Memo::DamagedPlayers`]). Remembering it again does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_damaged_player(&mut self, source: L::Slot, player: Seat) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == source
                && let Memo::DamagedPlayers(players) = &mut e.memo
            {
                players.insert(player);
                return Ok(());
            }
        }
        self.remember(source, Memo::DamagedPlayers(PlayerSet::only(player)))
    }

    /// The players the source damaged this game, even if it left before resolution.
    /// See CR 608.2h, "the effect uses the object's last known information."
    pub fn damaged_this_game_by(&self, source: ObjectRef<L>) -> PlayerSet {
        if self.is_current(source) {
            return self.players_damaged_this_game(source.slot);
        }
        self.last_known(source)
            .map_or(PlayerSet::NOBODY, LastKnown::damaged_players)
    }

    /// The players to whom the permanent in `source` has dealt damage this game, as the object it is
    /// now ([`vellum_card::PlayerDamage::ByThis`]).
    pub fn players_damaged_this_game(&self, source: L::Slot) -> PlayerSet {
        self.memos
            .find(Kinds::USED_THIS_TURN, source, |memo| {
                if let Memo::DamagedPlayers(players) = memo {
                    Some(players)
                } else {
                    None
                }
            })
            .unwrap_or(PlayerSet::NOBODY)
    }

    /// Has the planeswalker in `slot` remember that `source` dealt it damage
    /// ([`Memo::DamagedThisGameBy`]). Remembering it again does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_damaged_this_game(
        &mut self,
        slot: L::Slot,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        let kind = LinkKind::DamagedThisGame;
        if self.linked(kind, source).contains(slot) {
            return Ok(());
        }
        self.remember(slot, Memo::linked(kind, source))
    }
}
