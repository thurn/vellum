// Generated from the card store by `just card header`: notes go below the end marker.
//! Camera Launcher {3}
//! Artifact Creature — Construct, 2/2
//!
//! Exhaust — {3}: Put a +1/+1 counter on this creature. Create a 1/1 colorless Thopter artifact
//! creature token with flying. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Camera Launcher
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CameraLauncher
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .exhaust()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &THOPTER, 1),
        ]))])
    .card()
    .creating(&[&THOPTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
