// Generated from the card store by `just card header`: notes go below the end marker.
//! Boris Devilboon {3}{B}{R}
//! Legendary Creature — Zombie Wizard, 2/2
//!
//! {2}{B}{R}, {T}: Create a 1/1 black and red Demon creature token named Minor Demon.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Boris Devilboon
static MINOR_DEMON: CardDef = Token::MinorDemon.card();

pub static CARD: CardDef =
    Printed::BorisDevilboon
        .abilities(&[
            Ability::activated(Cost::of(mana("{2}{B}{R}"), &[CostPart::TAP]))
                .effect(&create_tokens(you(), &MINOR_DEMON, 1)),
        ])
        .card()
        .creating(&[&MINOR_DEMON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
