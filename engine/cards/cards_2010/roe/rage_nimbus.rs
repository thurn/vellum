// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Nimbus {2}{R}
//! Creature — Elemental, 5/3
//!
//! Defender, flying
//! {1}{R}: Target creature attacks this turn if able.
// End of the generated card header.
// Provisional (unread e9f4b4c62902, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageNimbus
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
