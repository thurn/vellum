// Generated from the card store by `just card header`: notes go below the end marker.
//! Laquatus's Champion {4}{B}{B}
//! Creature — Nightmare Horror, 6/3
//!
//! When this creature enters, target player loses 6 life.
//! When this creature leaves the battlefield, that player gains 6 life.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaquatussChampion
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::LinkPlayer(target_player()),
                lose_life(target_player(), 6),
            ])),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&Effect::ForLinkedPlayer(&gain_life(Players::ThatPlayer, 6))),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
