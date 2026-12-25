// Generated from the card store by `just card header`: notes go below the end marker.
//! Unassuming Sage {1}{W}
//! Creature — Human Peasant Wizard, 2/2
//!
//! When this creature enters, you may pay {2}. If you do, create a Sorcerer Role token attached to
//! it. (Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SORCERER_ROLE, create_role};

pub static CARD: CardDef = Printed::UnassumingSage
    .abilities(&[when_enters(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(
            if_you_do(),
            &Effect::Keyword(&create_role(&SORCERER_ROLE, Objects::TriggeredOn)),
        ),
    ]))])
    .card()
    .creating(&[&SORCERER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
