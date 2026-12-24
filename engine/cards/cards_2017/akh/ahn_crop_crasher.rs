// Generated from the card store by `just card header`: notes go below the end marker.
//! Ahn-Crop Crasher {2}{R}
//! Creature — Minotaur Warrior, 3/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! You may exert this creature as it attacks. When you do, target creature can't block this turn.
//! (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread c8b92a40ef8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AhnCropCrasher
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
