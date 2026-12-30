// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttling Sentinel {1}{G/U}{G/U}
//! Creature — Crab Elf, 3/2
//!
//! Flash
//! Vigilance
//! When this creature enters, put a +1/+1 counter on another target creature you control. Until end
//! of turn, that creature becomes a blue Crab in addition to its other types and gains hexproof.
//! (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuttlingSentinel
    .keywords(Keywords::FLASH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[
                    Modification::SetColors(Colors::BLUE),
                    Modification::AddSubtype(Subtype::Crab),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
