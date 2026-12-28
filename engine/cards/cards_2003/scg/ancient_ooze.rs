// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Ooze {5}{G}{G}
//! Creature — Ooze, */*
//!
//! Ancient Ooze's power and toughness are each equal to the total mana value of other creatures you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientOoze
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::ManaValue(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            &Amount::ManaValue(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        )],
    })])
    .card();
