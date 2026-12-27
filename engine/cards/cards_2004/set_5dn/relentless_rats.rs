// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Rats {1}{B}{B}
//! Creature — Rat, 2/2
//!
//! This creature gets +1/+1 for each other creature on the battlefield named Relentless Rats.
//! A deck can have any number of cards named Relentless Rats.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessRats
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Relentless Rats"),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Relentless Rats"),
                ])))),
                PtSigns::Plus,
            )],
        }),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
