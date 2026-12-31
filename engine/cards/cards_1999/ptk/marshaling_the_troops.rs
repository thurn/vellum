// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshaling the Troops {1}{G}
//! Sorcery
//!
//! Tap any number of untapped creatures you control. You gain 4 life for each creature tapped this
//! way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshalingTheTroops
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
                Filter::Not(&Filter::Tapped),
            ])),
            Prompt::new(Purpose::Choose),
        ),
        Effect::Tap(those()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(4, &Amount::ThatMany),
        },
    ]))])
    .card();
