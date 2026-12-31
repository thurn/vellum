//! Effects that last "until this card is cast from exile" ([`Duration::UntilCastFromExile`]). The
//! card in exile holds each ([`Memo::Holds`]), then the spell it is while it is being cast, and the
//! effect ends once the spell has been cast.
//!
//! Effects that last "until a player casts a creature spell" ([`Duration::UntilPlayerCasts`]) end
//! here too, as any spell of the types their source card names becomes cast.
//!
//! Implements: none. Keeps which cast ends an effect.

use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::memos::Memo;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;
use vellum_card::Types;

impl<L: Layout> State<L> {
    /// The timestamp the next effect that begins takes, unless they are numbered again first: what
    /// [`State::hold_until_cast`] tells new effects by.
    pub fn next_timestamp(&self) -> u16 {
        self.zones.next_timestamp
    }

    /// Has the card in exile in `slot` hold each effect of [`Duration::UntilCastFromExile`] that
    /// began since `since` ([`State::next_timestamp`]), so that casting the card ends it.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn hold_until_cast(&mut self, slot: L::Slot, since: u16) -> Result<(), Full> {
        let next = self.zones.next_timestamp;
        // Timestamps numbered again leave only the newest effect known to be new.
        let since = if next < since {
            next.saturating_sub(1)
        } else {
            since
        };
        let begun: Vec<u16> = (self.effects.entries.iter())
            .filter(|e| e.duration == Duration::UntilCastFromExile && e.timestamp >= since)
            .map(|e| e.timestamp)
            .collect();
        self.hold_again(slot, &begun)
    }

    /// The effects of [`Duration::UntilCastFromExile`] that the object in `slot` holds, by timestamp:
    /// read of a card about to be cast, for the spell to hold ([`State::hold_again`]).
    #[cold]
    #[inline(never)]
    pub fn held_until_cast(&self, slot: L::Slot) -> Vec<u16> {
        let lasting = |timestamp| {
            (self.effects.entries.iter())
                .any(|e| e.duration == Duration::UntilCastFromExile && e.timestamp == timestamp)
        };
        (self.memos.held())
            .filter(|&(holder, timestamp)| holder == slot && lasting(timestamp))
            .map(|(_, timestamp)| timestamp)
            .collect()
    }

    /// Has the object in `slot` hold the effects that began at `timestamps`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn hold_again(&mut self, slot: L::Slot, timestamps: &[u16]) -> Result<(), Full> {
        for timestamp in timestamps {
            self.remember(slot, Memo::Holds(timestamp.to_le_bytes()))?;
        }
        Ok(())
    }

    /// Ends the effects that last until the spell in `slot` was cast from exile, which it has been
    /// now. Says whether any ended.
    #[cold]
    #[inline(never)]
    pub fn end_until_cast(&mut self, slot: L::Slot) -> bool {
        let held = self.held_until_cast(slot);
        if held.is_empty() {
            return false;
        }
        let done = (self.effects)
            .end(|e| !(e.duration == Duration::UntilCastFromExile && held.contains(&e.timestamp)))
            .and(self.memos.end_holds(|timestamp| held.contains(&timestamp)));
        self.settle_ended(done);
        done.any
    }

    /// Whether an effect lasts "until a player casts a creature spell", or a spell of other types,
    /// so that the cast of a spell has to be compared with it.
    #[inline]
    pub fn awaits_a_cast(&self) -> bool {
        (self.effects.entries.iter()).any(|e| e.duration == Duration::UntilPlayerCasts)
    }

    /// Ends the effects that last until a player casts a spell of one of `types`, which one just
    /// has (see CR 601.2i). Says whether any ended.
    #[cold]
    #[inline(never)]
    pub fn end_until_player_casts(&mut self, t: &GameTable, types: Types) -> bool {
        let done = self.effects.end(|e| {
            e.duration != Duration::UntilPlayerCasts
                || !(t.cast_that_ends(e.source)).is_some_and(|awaited| types.intersects(awaited))
        });
        self.settle_ended(done);
        done.any
    }

    /// Ends the effects that last until a player rolls `result`, which one just has
    /// ([`Duration::EndOfTurnOrRolled`]). Says whether any ended.
    #[cold]
    #[inline(never)]
    pub fn end_until_rolled(&mut self, t: &GameTable, result: i64) -> bool {
        let done = self.effects.end(|e| {
            e.duration != Duration::EndOfTurnOrRolled
                || (t.roll_that_ends(e.source)).is_none_or(|awaited| i64::from(awaited) != result)
        });
        self.settle_ended(done);
        done.any
    }
}
