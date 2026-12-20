// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Bones {2}{B}
//! Creature — Skeleton, 1/1
//!
//! {3}{B}, {T}: Target creature gains swampwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Swamp.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 23ba048b30f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessBones
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
