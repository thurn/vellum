// Generated from the card store by `just card header`: notes go below the end marker.
//! Alabaster Mage {1}{W}
//! Creature — Human Wizard, 2/1
//!
//! {1}{W}: Target creature you control gains lifelink until end of turn. (Damage dealt by the
//! creature also causes its controller to gain that much life.)
// End of the generated card header.
// Phase draft c73572c1da8d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabasterMage
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))])
    .card();
