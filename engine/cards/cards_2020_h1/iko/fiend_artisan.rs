// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiend Artisan {B/G}{B/G}
//! Creature — Nightmare, 1/1
//!
//! This creature gets +1/+1 for each creature card in your graveyard.
//! {X}{B/G}, {T}, Sacrifice another creature: Search your library for a creature card with mana
//! value X or less, put it onto the battlefield, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread cae7e981f245, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendArtisan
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
        Ability::activated(Cost::of(
            mana("{X}{B/G}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
            ],
        ))
        .as_a_sorcery()
        .effect(&search(
            you(),
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
