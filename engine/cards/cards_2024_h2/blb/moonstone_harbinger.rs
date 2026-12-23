// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonstone Harbinger {2}{B}
//! Creature — Bat Warrior, 1/3
//!
//! Flying, deathtouch
//! Whenever you gain or lose life during your turn, Bats you control get +1/+0 and gain deathtouch
//! until end of turn. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GAIN: Trigger = Trigger::gains_life(Players::You);
pub static CARD: CardDef = Printed::MoonstoneHarbinger
    .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    .abilities(&[
        Ability::triggered(&Trigger::loses_life(Players::You).also(&GAIN))
            .triggers_while(&Condition::TurnOf(Players::You))
            .triggers_once_each_turn()
            .effect(&modify(
                permanents(Filter::All(&[Filter::Subtype(Subtype::Bat), yours()])),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
