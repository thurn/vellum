// Generated from the card store by `just card header`: notes go below the end marker.
//! Manticore of the Gauntlet {4}{R}
//! Creature — Manticore, 5/4
//!
//! When this creature enters, put a -1/-1 counter on target creature you control. This creature
//! deals 3 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ManticoreOfTheGauntlet
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(3),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
