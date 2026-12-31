// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Horror {3}{B}{B}{B}
//! Creature — Horror, 7/7
//!
//! First strike
//! At the beginning of your upkeep, destroy this creature unless you pay {3}{B}{B}{B}. If this
//! creature is destroyed this way, it deals 7 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicHorror
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            unless_pays(&destroy(this()), you(), mana("{3}{B}{B}{B}")),
            if_then(
                Condition::Compare(
                    Amount::DestroyedThisWay,
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &deal_damage_to(you(), 7),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
