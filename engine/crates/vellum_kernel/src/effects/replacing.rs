//! Replacements of a zone change, of counters being put or of token creation that a resolved
//! spell or ability started, in the Effects store (see [CR 614.1a]): "Effects that use the word 'instead' are replacement effects." Unlike an
//! [`super::Payload::Move`], which is on one object, each is one entry on a player and applies to
//! whatever its filter accepts for them as it would move or be given counters, or to the tokens
//! that would be created under their control.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores and reads the effects, which the rules apply to these events.

use vellum_card::{ColorChanges, FaceAbility, FaceIx};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

use super::{Affects, Kinds, Payload};

/// A resolved [`vellum_card::Effect::ReplaceUntil`]: the instruction, by the face, ability (none
/// for the face's spell) and place among such instructions
/// ([`vellum_card::Ability::lasting_replacement_part`]) on its source card, and the color words of its
/// text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LastingReplacement {
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    pub part: u8,
    pub colors: ColorChanges,
}

/// A [`LastingReplacement`] in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastingReplacementAt<L: Layout> {
    /// The card whose spell or ability started it.
    pub source: L::Card,
    /// When it began: what tells it from another of the same source, as entries before it end.
    pub timestamp: u16,
    /// The player who controlled that spell or ability, "you" in it.
    pub player: Seat,
    pub effect: LastingReplacement,
}

impl<L: Layout> State<L> {
    /// Whether a [`LastingReplacement`] is in force. One AND.
    #[inline]
    pub fn has_lasting_replacements(&self) -> bool {
        self.effects.kinds.0 & Kinds::REPLACING != 0
    }

    /// The replacements of zone changes, counters and token creation in force that resolved
    /// spells and abilities started, in the order they began. With none, one AND.
    #[inline]
    pub fn lasting_replacements(&self) -> impl Iterator<Item = LastingReplacementAt<L>> + '_ {
        (self.effects.of(Kinds::REPLACING).iter()).filter_map(|e| match (e.affected, e.payload) {
            (Affects::Player(player), Payload::Replacing(effect)) => Some(LastingReplacementAt {
                source: e.source,
                timestamp: e.timestamp,
                player,
                effect,
            }),
            _ => None,
        })
    }

    /// Ends the replacement that `source` started at `timestamp`, as its one use is made: "the next
    /// time one or more enchantment creatures you control enter this turn".
    #[cold]
    #[inline(never)]
    pub fn use_up_lasting_replacement(&mut self, source: L::Card, timestamp: u16) {
        let done = self.effects.end(|e| {
            !(matches!(e.payload, Payload::Replacing(_))
                && e.source == source
                && e.timestamp == timestamp)
        });
        self.settle_ended(done);
    }
}
