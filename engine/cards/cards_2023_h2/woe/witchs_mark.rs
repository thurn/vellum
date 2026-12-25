// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Mark {1}{R}
//! Sorcery
//!
//! You may discard a card. If you do, draw two cards.
//! Create a Wicked Role token attached to up to one target creature you control. (If you control
//! another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this
//! token is put into a graveyard, each opponent loses 1 life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::WitchsMark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
            Effect::Keyword(&create_role(&WICKED_ROLE, target())),
        ]))])
    .card()
    .creating(&[&WICKED_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
