// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Man, Inferno Incarnate {2}{R}
//! Legendary Creature — Elemental Villain, 0/0
//!
//! When Molten Man enters, search your library for a basic Mountain card, put it onto the
//! battlefield tapped, then shuffle.
//! Molten Man gets +1/+1 for each Mountain you control.
//! When Molten Man leaves the battlefield, sacrifice a land.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenManInfernoIncarnate
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice_chosen(
            you(),
            Filter::Types(Types::LAND),
            1,
        )),
    ])
    .card();
