// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Deathfang {4}{U}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you sacrifice a creature, target opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 752f96143b7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessDeathfang
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .target(&TargetSpec::opponent())
    .effect(&sacrifice_chosen(
        target_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
