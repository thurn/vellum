//! Replacements of a player's next loss of the game that a resolved spell or ability started, in the
//! Effects store: "the next time you would lose the game this turn, instead draw seven cards and your
//! life total becomes 1" (see [CR 614.1a]): "Effects that use the word “instead” are replacement
//! effects." Each is one entry on the player, kept as one that replaces a draw is ([`NextDraw`]). The
//! loss it replaces uses it up.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores, finds and ends the effects, which the rules apply to losses.

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::state::State;

use super::{Affects, Kinds, NextDrawAt, Payload};

impl<L: Layout> State<L> {
    /// Whether some player's next loss is replaced. One AND.
    #[inline]
    pub fn has_next_losses(&self) -> bool {
        self.effects.kinds.0 & Kinds::NEXT_LOSS != 0
    }

    /// Whether a replacement of a loss that is still in force was made by `by`.
    pub(crate) fn next_loss_by(&self, by: ObjectRef<L>) -> bool {
        self.has_next_losses()
            && (self.effects.of(Kinds::NEXT_LOSS).iter())
                .any(|e| matches!(e.payload, Payload::NextLoss(next) if next.by == Some(by)))
    }

    /// The replacements of `player`'s next loss, in the order they began.
    pub fn next_losses(&self, player: Seat) -> impl Iterator<Item = NextDrawAt<L>> + '_ {
        (self.effects.of(Kinds::NEXT_LOSS).iter()).filter_map(move |e| {
            match (e.affected, e.payload) {
                (Affects::Player(whose), Payload::NextLoss(instead)) if whose == player => {
                    Some(NextDrawAt {
                        source: e.source,
                        timestamp: e.timestamp,
                        instead,
                    })
                }
                _ => None,
            }
        })
    }

    /// Ends the replacement `used` of `player`'s next loss, as it replaces one. Another like it
    /// stays in force.
    #[cold]
    #[inline(never)]
    pub fn use_up_next_loss(&mut self, player: Seat, used: &NextDrawAt<L>) {
        let done = (self.effects).end(|e| {
            !(e.timestamp == used.timestamp
                && e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::NextLoss(_)))
        });
        self.settle_ended(done);
    }
}
