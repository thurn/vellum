// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidisi's Faithful {U}
//! Creature — Snake Wizard, 0/4
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread f3ac9f2d5081, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidisisFaithful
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
        .effect(&return_to_hand(target())),
    ])
    .card();
