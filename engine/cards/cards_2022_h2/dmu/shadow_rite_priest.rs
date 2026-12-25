// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow-Rite Priest {1}{B}
//! Creature — Human Cleric, 2/2
//!
//! Other Clerics you control get +1/+1.
//! {3}{B}{B}, {T}, Sacrifice another Cleric: Search your library for a black creature card, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread d91631ef9403, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowRitePriest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Cleric),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(
            mana("{3}{B}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Subtype(Subtype::Cleric)),
            ],
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
