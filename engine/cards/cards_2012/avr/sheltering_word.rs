// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltering Word {1}{G}
//! Instant
//!
//! Target creature you control gains hexproof until end of turn. You gain life equal to that
//! creature's toughness. (A creature with hexproof can't be the target of spells or abilities your
//! opponents control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteringWord
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
