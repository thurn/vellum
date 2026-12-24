// Generated from the card store by `just card header`: notes go below the end marker.
//! Ollenbock Escort {W}
//! Creature — Human Cleric, 1/1
//!
//! Vigilance
//! Sacrifice this creature: Target creature you control with a +1/+1 counter on it gains lifelink
//! and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 0d89a4b72225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OllenbockEscort
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
