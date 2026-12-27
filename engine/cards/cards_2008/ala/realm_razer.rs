// Generated from the card store by `just card header`: notes go below the end marker.
//! Realm Razer {3}{R}{G}{W}
//! Creature — Beast, 4/2
//!
//! When this creature enters, exile all lands.
//! When this creature leaves the battlefield, return the exiled cards to the battlefield tapped
//! under their owners' control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealmRazer
    .abilities(&[
        when_enters(&exile_linked(permanents(Filter::Types(Types::LAND)))),
        Ability::triggered(&Trigger::LEAVES).effect(&put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(exiled_with_this())
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
