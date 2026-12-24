// Generated from the card store by `just card header`: notes go below the end marker.
//! Rock Basilisk {4}{R}{G}
//! Creature — Basilisk, 4/5
//!
//! Whenever this creature blocks or becomes blocked by a non-Wall creature, destroy that creature
//! at end of combat.
// End of the generated card header.
// Provisional (unread f0664706195b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockBasilisk
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::blocks_or_becomes_blocked_by(
                    &const {
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Subtype(Subtype::Wall)),
                        ])
                    },
                )
            },
        )
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();
