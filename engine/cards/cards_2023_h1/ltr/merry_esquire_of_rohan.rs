// Generated from the card store by `just card header`: notes go below the end marker.
//! Merry, Esquire of Rohan {R}{W}
//! Legendary Creature — Halfling Knight, 2/2
//!
//! Haste
//! Merry has first strike as long as it's equipped.
//! Whenever you attack with Merry and another legendary creature, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

pub static CARD: CardDef = Printed::MerryEsquireOfRohan
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&Trigger::attacks_with_other(
            vellum_card::Subject::This,
            &LEGENDARY_CREATURE,
            Players::You,
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
