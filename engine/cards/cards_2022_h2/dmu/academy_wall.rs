// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Wall {2}{U}
//! Creature — Wall, 0/5
//!
//! Defender
//! Whenever you cast an instant or sorcery spell, you may draw a card. If you do, discard a card.
//! This ability triggers only once each turn.
// End of the generated card header.
// Phase draft e1447815ac22: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .triggers_once_each_turn()
            .effect(&sequence(&[
                may(you(), &draw(you(), 1)),
                if_then(Condition::Did, &discard(you(), 1)),
            ])),
    ])
    .card();
