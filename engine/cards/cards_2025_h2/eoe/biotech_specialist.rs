// Generated from the card store by `just card header`: notes go below the end marker.
//! Biotech Specialist {R}{G}
//! Creature — Insect Scientist, 1/3
//!
//! When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
//! Whenever you sacrifice an artifact, this creature deals 2 damage to target opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::BiotechSpecialist
    .abilities(&[
        when_enters(&create_tokens(you(), &LANDER, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 2)),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
