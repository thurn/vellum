// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte of Aclazotz {2}{B}
//! Creature — Vampire Cleric, 1/4
//!
//! {T}, Sacrifice another creature or artifact: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread d9fc115ed256, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolyteOfAclazotz
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ])),
    ]))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
