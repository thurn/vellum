//! What dealt damage this turn: "three or more sources you controlled dealt damage this turn",
//! "a creature that dealt damage this turn".
//!
//! Each is one entry on the player who controlled the source, with the payload
//! [`Payload::DamageSource`]. It names the source as it was when it dealt the damage, so it
//! outlives a source that leaves, and a permanent that returns is another source (see CR 400.7).
//! The entries end as the next turn begins and not in the cleanup step, where a source may still
//! deal damage. They are written only in a game with [`crate::Capability::RecordsDamageSources`].
//!
//! Implements: none. Records the sources of the damage that the rules deal.

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;
use crate::store::Duration;

use super::{Affects, Continuous, Effects, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Notes that `source` dealt damage this turn while `player` controlled it, and returns
    /// whether that was not noted yet: a source that deals damage twice is still one source.
    /// [`Full`] if the Effects store has no room for it.
    pub fn note_damage_source(&mut self, player: Seat, source: ObjectRef<L>) -> Result<bool, Full> {
        let noted = (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).any(|e| {
            e.affected == Affects::Player(player) && e.payload == Payload::DamageSource(source)
        });
        if noted {
            return Ok(false);
        }
        self.start_effect(
            self.card(source.slot),
            Continuous::DamageSource(player, source),
            Duration::Indefinite,
        )?;
        Ok(true)
    }

    /// Whether `object` dealt damage this turn, whoever controlled it as it did
    /// ([`vellum_card::Filter::DealtDamageAsSourceThisTurn`]). With no source noted, one AND.
    #[inline]
    pub fn was_damage_source(&self, object: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::DamageSource(object))
    }
}

impl<L: Layout> Effects<L> {
    /// Ends the notes of what dealt damage, as the next turn begins. With none, one AND. They are
    /// on players and change no layer, so the state has nothing to settle.
    #[inline]
    pub(crate) fn forget_damage_sources(&mut self) {
        if self.kinds.0 & Kinds::DAMAGE_SOURCE != 0 {
            self.end(|e| !matches!(e.payload, Payload::DamageSource(_)));
        }
    }

    /// Notes of `to`, the tokens split off the stack `from`, what is noted of the stack: each
    /// token of a stack that dealt damage dealt it. No player's count of sources changes, since
    /// each token was counted as the stack dealt the damage.
    pub(crate) fn split_damage_source(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
    ) -> Result<(), Full> {
        if self.kinds.0 & Kinds::DAMAGE_SOURCE == 0 {
            return Ok(());
        }
        for i in 0..self.entries.len() {
            let mut entry = self.entries.as_slice()[i];
            if entry.payload == Payload::DamageSource(from) {
                entry.payload = Payload::DamageSource(to);
                self.entries.push(entry)?;
            }
        }
        Ok(())
    }
}
