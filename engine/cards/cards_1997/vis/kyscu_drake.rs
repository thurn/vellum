// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyscu Drake {3}{G}
//! Creature — Drake, 2/2
//!
//! Flying
//! {G}: This creature gets +0/+1 until end of turn. Activate only once each turn.
//! Sacrifice this creature and a creature named Spitting Drake: Search your library for a card
//! named Viashivan Dragon, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyscuDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(0, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[
            CostPart::SACRIFICE,
            CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Named("Spitting Drake"),
            ])),
        ]))
        .effect(&search(
            you(),
            Filter::Named("Viashivan Dragon"),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
