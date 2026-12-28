// Generated from the card store by `just card header`: notes go below the end marker.
//! Souls of the Faultless {W}{B}{B}
//! Creature — Spirit, 0/4
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt combat damage, you gain that much life and attacking player
//! loses that much life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The active player, who is the attacking player whenever combat damage is dealt.
const ATTACKING_PLAYER: Players =
    Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You));

pub static CARD: CardDef = Printed::SoulsOfTheFaultless
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::This, true)).effect(
            &sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Carried,
                },
                Effect::LoseLife {
                    player: ATTACKING_PLAYER,
                    amount: Amount::Carried,
                },
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
