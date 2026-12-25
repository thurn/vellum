// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Reliquary {1}{G}{W}
//! Creature — Human Knight, 2/2
//!
//! This creature gets +1/+1 for each land card in your graveyard.
//! {T}, Sacrifice a Forest or Plains: Search your library for a land card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 6704688280e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheReliquary
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Subtype(Subtype::Plains),
            ])),
        ]))
        .effect(&search(
            you(),
            Filter::Types(Types::LAND),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
