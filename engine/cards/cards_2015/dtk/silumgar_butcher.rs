// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Butcher {4}{B}
//! Creature — Zombie Djinn, 3/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 04109181f40f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarButcher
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
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
