// Generated from the card store by `just card header`: notes go below the end marker.
//! Biotech Specialist {R}{G}
//! Creature — Insect Scientist, 1/3
//!
//! When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
//! Whenever you sacrifice an artifact, this creature deals 2 damage to target opponent.
// End of the generated card header.
// Phase draft c672e68021d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
