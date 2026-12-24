// Generated from the card store by `just card header`: notes go below the end marker.
//! Paranormal Analyst {1}{U}
//! Creature — Human Detective, 1/3
//!
//! Whenever you manifest dread, put a card you put into your graveyard this way into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParanormalAnalyst
    .abilities(&[
        Ability::triggered(&Trigger::manifests_dread(Players::You)).effect(&sequence(&[
            choose(
                you(),
                Objects::TriggeredOn,
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
