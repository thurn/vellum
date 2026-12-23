// Generated from the card store by `just card header`: notes go below the end marker.
//! Wight of the Reliquary {B}{G}
//! Creature — Zombie Knight, 2/2
//!
//! Vigilance
//! This creature gets +1/+1 for each creature card in your graveyard.
//! {T}, Sacrifice another creature: Search your library for a land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 801ec0f3a583: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WightOfTheReliquary
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ]))
        .effect(&search(
            you(),
            Filter::Types(Types::LAND),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
