// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Musher {3}{B}
//! Snow Creature — Zombie, 2/3
//!
//! Snow landwalk (This creature can't be blocked as long as defending player controls a snow land.)
//! {S}: Regenerate this creature. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieMusher
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::DefendingPlayerControls(&Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ])),
        )),
        Ability::activated(Cost::mana(mana("{S}"))).effect(&regenerate(this())),
    ])
    .card();
