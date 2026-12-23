// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazardroot Herbalist {2}{G}
//! Creature — Rabbit Druid, 1/4
//!
//! Whenever you attack, target creature you control gets +1/+0 until end of turn. If that creature
//! is a token, it also gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazardrootHerbalist
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Token(target()),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
