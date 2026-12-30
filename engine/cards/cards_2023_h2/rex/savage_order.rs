// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Order {2}{G}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature with power 4 or greater.
//! Search your library for a Dinosaur creature card, put it onto the battlefield, then shuffle. It
//! gains indestructible until your next turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageOrder
    .additional_cost(&[CostPart::sacrifice(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_least(4),
    ]))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dinosaur),
            ]),
            Found::OntoBattlefield,
        ),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::UntilYourNextTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
