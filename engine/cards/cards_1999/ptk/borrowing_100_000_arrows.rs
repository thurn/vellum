// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowing 100,000 Arrows {2}{U}
//! Sorcery
//!
//! Draw a card for each tapped creature target opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Borrowing100000Arrows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents_controlled_by(
                &target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            )),
        })])
    .card();
