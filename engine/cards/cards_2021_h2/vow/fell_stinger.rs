// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Stinger {2}{B}
//! Creature — Zombie Scorpion, 3/2
//!
//! Deathtouch
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, target player draws two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread bdc4f58eb9c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FellStinger
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            lose_life(target_player(), 2),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
