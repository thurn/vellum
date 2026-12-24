// Generated from the card store by `just card header`: notes go below the end marker.
//! Bar the Gate {2}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell. Venture into the dungeon. (Enter the first room
//! or advance to the next room.)
// End of the generated card header.
// Provisional (unread 96af9ce3e4a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarTheGate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[counter(target()), venture(you())]))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
