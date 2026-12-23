// Generated from the card store by `just card header`: notes go below the end marker.
//! Ifnir Deadlands
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add {B}.
//! {2}{B}{B}, {T}, Sacrifice a Desert: Put two -1/-1 counters on target creature an opponent
//! controls. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 489c524a622b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IfnirDeadlands
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Black),
        ),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::MinusOne, 2)),
    ])
    .card();
