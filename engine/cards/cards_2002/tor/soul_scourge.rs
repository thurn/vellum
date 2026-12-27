// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Scourge {4}{B}
//! Creature — Nightmare Horror, 3/2
//!
//! Flying
//! When this creature enters, target player loses 3 life.
//! When this creature leaves the battlefield, that player gains 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulScourge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::LinkPlayer(target_player()),
                lose_life(target_player(), 3),
            ])),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&Effect::ForLinkedPlayer(&gain_life(Players::ThatPlayer, 3))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
