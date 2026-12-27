// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Reap {1}{B}
//! Sorcery
//!
//! Destroy target nongreen creature. Its controller loses 3 life if you've cast another black spell
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulReap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::GREEN)),
        ])))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::CastAnother(&Filter::Colors(Colors::BLACK)),
                &lose_life(Players::ControllerOf(target()), 3),
            ),
        ]))])
    .card();
