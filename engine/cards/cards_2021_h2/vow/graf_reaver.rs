// Generated from the card store by `just card header`: notes go below the end marker.
//! Graf Reaver {1}{B}
//! Creature — Zombie Warrior, 3/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, destroy target planeswalker.
//! At the beginning of your upkeep, this creature deals 1 damage to you.
// End of the generated card header.
// Provisional (unread e5bef902b94b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrafReaver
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
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&destroy(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
