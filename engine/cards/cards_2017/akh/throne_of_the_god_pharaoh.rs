// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of the God-Pharaoh {2}
//! Legendary Artifact
//!
//! At the beginning of your end step, each opponent loses life equal to the number of tapped
//! creatures you control.
// End of the generated card header.
// Provisional (unread 4329a0bc3480, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneOfTheGodPharaoh
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]))),
        }),
    ])
    .card();
