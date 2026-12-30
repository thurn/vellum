//! The effects of static abilities that go on after their permanent has left the battlefield.
//!
//! "If this enchantment leaves the battlefield, this effect continues until end of turn."
//! ([`vellum_card::Ability::lingering`]) As such a permanent leaves, each of these effects starts
//! as an entry on the game as a whole, which the layers apply with no permanent behind it. The
//! entry names the ability by its card, its face and its place there, so it goes on finding what
//! it affects at every moment (see CR 611.3a), as the ability did.
//!
//! Implements: none. Stores the effects that the rules' layers apply.

use vellum_card::{Ability, AbilityIx, FaceIx};

use super::{Affects, Continuous, Kinds, Payload};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

/// The static ability whose effect goes on without its permanent, and who "you" is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lingering {
    /// The permanent's last controller.
    pub you: Seat,
    pub face: FaceIx,
    pub ability: AbilityIx,
}

/// One entry of the store ([`State::lingering_effects`]).
#[derive(Clone, Copy, Debug)]
pub struct LingeringEffect<L: Layout> {
    /// The card the ability is printed on.
    pub source: L::Card,
    pub timestamp: u16,
    pub what: Lingering,
}

impl<L: Layout> LingeringEffect<L> {
    /// The ability itself.
    #[allow(
        clippy::disallowed_methods,
        reason = "names the ability by the card, face and place it had as its permanent left"
    )]
    pub fn ability(&self, t: &GameTable) -> &'static Ability {
        &t.def(self.source).face(self.what.face).abilities[self.what.ability.index()]
    }
}

impl<L: Layout> State<L> {
    /// Starts the effect of each such ability of the permanent in `slot`, which `you` control and
    /// which is about to leave the battlefield, until end of turn and with the permanent's own
    /// timestamp. The effect began in layer 4, or the card table would have refused it, so it was
    /// applying even if an effect took the ability away in layer 6 (see CR 613.6: "it will continue
    /// to be applied to the same set of objects in each other applicable layer and/or sublayer, even
    /// if the ability generating the effect is removed during this process"). It reads no layer
    /// result, since the first effect started makes them stale.
    ///
    /// # Errors
    ///
    /// If the store has no room.
    #[cold]
    #[inline(never)]
    pub fn start_lingering(&mut self, t: &GameTable, slot: L::Slot, you: Seat) -> Result<(), Full> {
        let what = self.definition(slot);
        let (source, face) = what.record(t);
        let timestamp = self.object(slot).timestamp();
        for (ability, n) in what.face(t).abilities.iter().zip(0..) {
            if !ability.lingers() {
                continue;
            }
            let ability = AbilityIx::new(n);
            let effect = Continuous::Lingering(Lingering { you, face, ability });
            self.push_effect(source, effect, Duration::EndOfTurn, timestamp)?;
        }
        Ok(())
    }

    /// The effects that go on without their permanent, in the order they started. With none live,
    /// one AND.
    pub fn lingering_effects(&self) -> impl Iterator<Item = LingeringEffect<L>> + '_ {
        (self.effects.of(Kinds::LINGERING).iter()).filter_map(|e| {
            let (Affects::Game, Payload::Lingering(what)) = (e.affected, e.payload) else {
                return None;
            };
            Some(LingeringEffect {
                source: e.source,
                timestamp: e.timestamp,
                what,
            })
        })
    }
}
