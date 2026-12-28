// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Bombshell {4}
//! Artifact Creature — Construct, 4/1
//!
//! When a player other than this creature's owner controls it, that player sacrifices it. If the
//! player does, this creature deals 7 damage to the player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const STOLEN: Condition = Condition::Is(Objects::This, Filter::Not(&Filter::OwnedByController));

pub static CARD: CardDef = Printed::BronzeBombshell
    .abilities(&[
        Ability::triggered(&Trigger::state(&STOLEN)).effect(&sequence(&[
            sacrifice(this()),
            if_then(Condition::Did, &deal_damage_to(you(), 7)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
