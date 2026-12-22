// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldera Hellion {3}{R}{R}
//! Creature — Hellion, 3/3
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! When this creature enters, it deals 3 damage to each creature.
// End of the generated card header.
// Phase draft 2cc203849a2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalderaHellion
    .abilities(&[
        Ability::devour(1),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(3),
        }),
    ])
    .card();
