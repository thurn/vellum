// Generated from the card store by `just card header`: notes go below the end marker.
//! HYDRA Infiltration {3}{B}
//! Enchantment
//!
//! When this enchantment enters, target opponent discards two cards.
//! Whenever a creature you control attacks alone, target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 0df6297620fb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::HydraInfiltration
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 2)),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .card();
