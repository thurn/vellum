// Generated from the card store by `just card header`: notes go below the end marker.
//! Meatsqueak, Hoard Lord {2}{G}
//! Legendary Creature — Squirrel, 2/3
//!
//! Whenever another creature dies, create a Food token. This ability triggers only once each turn.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! For every seven Foods you control, Squirrels you control get +3/+3.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

const FOOD_COUNT: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Subtype(Subtype::Food), Filter::Whose(&Players::You)]),
});

const FOOD_BONUS: Amount = Amount::Times(
    3,
    &Amount::DividedBy {
        of: &FOOD_COUNT,
        by: 7,
    },
);

pub static CARD: CardDef = Printed::MeatsqueakHoardLord
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Squirrel),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(&FOOD_BONUS, &FOOD_BONUS, PtSigns::Plus)],
        }),
    ])
    .card()
    .creating(&[&FOOD]);
