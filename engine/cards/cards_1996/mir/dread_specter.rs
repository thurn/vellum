// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Specter {3}{B}
//! Creature — Specter, 2/2
//!
//! Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature
//! at end of combat.
// End of the generated card header.
// Provisional (unread aef5a57f3a1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadSpecter
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::blocks_or_becomes_blocked_by(
                    &const {
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Colors(Colors::BLACK)),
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
