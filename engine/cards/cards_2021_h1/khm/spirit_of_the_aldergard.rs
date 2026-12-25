// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Aldergard {3}{G}
//! Snow Creature — Bear Spirit, 0/4
//!
//! When this creature enters, search your library for a snow land card, reveal it, put it into your
//! hand, then shuffle.
//! This creature gets +1/+0 for each other snow permanent you control.
// End of the generated card header.
// Provisional (unread ea052d02b63a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheAldergard
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
            Found::RevealToHand,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ])))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
