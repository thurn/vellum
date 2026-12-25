// Generated from the card store by `just card header`: notes go below the end marker.
//! Incisor Glider {1}{W}
//! Artifact Creature — Phyrexian Construct, 1/3
//!
//! Flying
//! Corrupted — Whenever this creature attacks, if an opponent has three or more poison counters,
//! creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncisorGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::PlayerCounters(Players::You, CounterKind::Poison),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
