// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyway Sniper {G}
//! Creature — Elf Archer, 1/2
//!
//! Reach (This creature can block creatures with flying.)
//! {2}{G}: This creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Phase draft 5b3edb4b8e8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywaySniper
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
