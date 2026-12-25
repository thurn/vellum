// Generated from the card store by `just card header`: notes go below the end marker.
//! Unscrupulous Agent {1}{B}
//! Creature — Elf Detective, 1/1
//!
//! When this creature enters, target opponent exiles a card from their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnscrupulousAgent
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
        ]))])
    .card();
