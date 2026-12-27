// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldera Hellion {3}{R}{R}
//! Creature — Hellion, 3/3
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! When this creature enters, it deals 3 damage to each creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalderaHellion
    .abilities(&[
        Ability::devour(1),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(3),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
