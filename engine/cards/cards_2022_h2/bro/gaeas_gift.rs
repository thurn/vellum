// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Gift {1}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. It gains reach, trample, hexproof, and
//! indestructible until end of turn. (It can't be the target of spells or abilities your opponents
//! control. Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 650b35e3aed7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasGift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::REACH
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::HEXPROOF)
                        .union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
