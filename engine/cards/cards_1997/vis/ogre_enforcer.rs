// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Enforcer {3}{R}{R}
//! Creature — Ogre, 4/4
//!
//! This creature can't be destroyed by lethal damage unless lethal damage dealt by a single source
//! is marked on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreEnforcer
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: Objects::This,
            rule: PermanentRule::LethalDamageFromOneSource,
        },
        when: When::AsUsual,
    })])
    .card();
