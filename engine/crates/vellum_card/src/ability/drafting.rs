//! Abilities that work only while cards are drafted ([CR 905.1a], [CR 905.2c]). Vellum holds
//! no draft of physical packs with these abilities, so none of them does anything in a game,
//! but a definition states every one.
//!
//! [CR 905.1a]: https://yawgatog.com/resources/magic-rules/#R9051a
//! [CR 905.2c]: https://yawgatog.com/resources/magic-rules/#R9052c

use super::{Ability, AbilityKind, OfKind};
use crate::ids::ZoneSet;

/// What a printed line about drafting says, one variant for each text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drafting {
    /// "Draft this card face up."
    FaceUp,
    /// "Instead of drafting a card from a booster pack, you may draft each card in that booster
    /// pack, one at a time. If you do, turn this card face down and you can't draft cards for
    /// the rest of this draft round."
    InsteadDraftWholePack,
    /// "As you draft a card, you may draft an additional card from that booster pack. If you
    /// do, put this card into that booster pack."
    ExtraPick,
    /// "Reveal this card as you draft it. The player to your right chooses a color, you choose
    /// another color, then the player to your left chooses a third color." The colors are read
    /// by [`crate::Filter::ColorNotedInDraft`].
    RevealAndChooseColors,
}

impl Ability {
    /// A line that works only during a draft. It works in no zone, so it is inert in a game,
    /// and stays one of the printed abilities that copies and ability loss read.
    pub const fn drafting(drafting: &'static Drafting) -> Ability {
        Ability {
            of_kind: OfKind::Drafting(drafting),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The line of an ability that works only during a draft ([`Ability::drafting`]).
    pub const fn drafting_line(&self) -> Option<&'static Drafting> {
        if let OfKind::Drafting(drafting) = self.of_kind {
            Some(drafting)
        } else {
            None
        }
    }
}
