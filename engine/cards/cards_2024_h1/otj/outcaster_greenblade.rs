// Generated from the card store by `just card header`: notes go below the end marker.
//! Outcaster Greenblade {2}{G}
//! Creature — Human Mercenary, 1/2
//!
//! When this creature enters, search your library for a basic land card or a Desert card, reveal
//! it, put it into your hand, then shuffle.
//! This creature gets +1/+1 for each Desert you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutcasterGreenblade
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Desert),
            ]),
            Found::RevealToHand,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Desert),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Desert),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
