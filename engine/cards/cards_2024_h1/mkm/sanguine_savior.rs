// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Savior {1}{W}{B}
//! Creature — Vampire Cleric, 2/1
//!
//! Flying, lifelink
//! Disguise {W/B}{W/B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, another target creature you control gains lifelink until
//! end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineSavior
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{W/B}{W/B}")))])
    .card();
