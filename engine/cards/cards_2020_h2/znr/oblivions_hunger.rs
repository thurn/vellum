// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion's Hunger {1}{B}
//! Instant
//!
//! Target creature you control gains indestructible until end of turn. Draw a card if that creature
//! has a +1/+1 counter on it. (Damage and effects that say "destroy" don't destroy the creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OblivionsHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Counters(nth_target(0), CounterKind::PlusOne),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
