// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyway Sniper {G}
//! Creature — Elf Archer, 1/2
//!
//! Reach (This creature can block creatures with flying.)
//! {2}{G}: This creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 5b3edb4b8e8e, rulings, ui): `just set debt` says what is left to settle.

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
