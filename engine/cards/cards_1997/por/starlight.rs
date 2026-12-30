// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlight {1}{W}
//! Sorcery
//!
//! You gain 3 life for each black creature target opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Starlight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                3,
                &Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::BLACK),
                    ]),
                )),
            ),
        })])
    .card();
