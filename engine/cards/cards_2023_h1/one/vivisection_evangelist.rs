// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivisection Evangelist {3}{W}{B}
//! Creature — Phyrexian Cleric, 4/4
//!
//! Vigilance
//! Corrupted — When this creature enters, if an opponent has three or more poison counters, destroy
//! target creature or planeswalker an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivisectionEvangelist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::PlayerCounters(Players::You, CounterKind::Poison),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
