// Generated from the card store by `just card header`: notes go below the end marker.
//! Honorable Scout {W}
//! Creature — Human Soldier Scout, 1/1
//!
//! When this creature enters, you gain 2 life for each black and/or red creature target opponent
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorableScout
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents_controlled_by(
                &target_player(),
                Filter::All(&[
                    creature(),
                    Filter::AnyOf(&[
                        Filter::Colors(Colors::BLACK),
                        Filter::Colors(Colors::RED),
                    ]),
                ]),
            )),
        ),
    })
    .target(&TargetSpec::opponent())])
    .card();
