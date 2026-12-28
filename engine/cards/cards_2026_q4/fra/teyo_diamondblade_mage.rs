// Generated from the card store by `just card header`: notes go below the end marker.
//! Teyo, Diamondblade Mage {3}{B}
//! Legendary Creature — Human Warlock, 3/1
//!
//! Flash
//! When Teyo enters, target permanent you control gains deathtouch until end of turn. Put a +1/+1
//! counter on it if it's a creature. Put a loyalty counter on it if it's a planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TeyoDiamondbladeMage
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Types(Types::CREATURE),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Types(Types::PLANESWALKER),
                ),
                &add_counters(target(), CounterKind::Loyalty, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .says_condition_last()
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::It),
            (4, Reference::It),
        ])])
    .card();
