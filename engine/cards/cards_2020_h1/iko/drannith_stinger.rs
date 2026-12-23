// Generated from the card store by `just card header`: notes go below the end marker.
//! Drannith Stinger {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! Whenever you cycle another card, this creature deals 1 damage to each opponent.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 8942cdb2ec3c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrannithStinger
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::Another(Filter::Any)) },
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::cycling(mana("{1}")),
    ])
    .card();
