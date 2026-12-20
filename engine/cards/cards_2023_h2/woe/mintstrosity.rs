// Generated from the card store by `just card header`: notes go below the end marker.
//! Mintstrosity {1}{B}
//! Creature — Horror, 3/1
//!
//! When this creature dies, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::Mintstrosity
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// A Food made by Mintstrosity enters untapped and is sacrificed as it is used, so no
    /// generated scenario tells its "{T}" from no tap at all. A tapped Food shows it.
    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("A tapped Food cannot be sacrificed for life")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[Card::Forest])
            .battlefield(P0, &[Card::Mintstrosity, Card::Forest, Card::Forest])
            .permanents(P0, &[Permanent::token(crate::tokens::FOOD_TOKEN).tapped()])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.can_activate(crate::tokens::FOOD_TOKEN, false),
                ME.life(20),
            ])];
}
