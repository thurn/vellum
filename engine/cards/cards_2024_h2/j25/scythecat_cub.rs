// Generated from the card store by `just card header`: notes go below the end marker.
//! Scythecat Cub {1}{G}
//! Creature — Cat, 2/2
//!
//! Trample
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you
//! control. If this is the second time this ability has resolved this turn, double the number of
//! +1/+1 counters on that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ScythecatCub
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&LANDFALL)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &double_counters(target(), CounterKind::PlusOne),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
