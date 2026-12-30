// Generated from the card store by `just card header`: notes go below the end marker.
//! Shakedown Heavy {2}{B}
//! Creature — Ogre Warrior, 6/4
//!
//! Menace
//! Whenever this creature attacks, defending player may have you draw a card. If they do, untap
//! this creature and remove it from combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShakedownHeavy
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&sequence(&[
        may(Players::DefendingPlayer, &draw(you(), 1)),
        if_then(
            if_you_do(),
            &sequence(&[
                Effect::Untap(this()),
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    this(),
                ))),
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
