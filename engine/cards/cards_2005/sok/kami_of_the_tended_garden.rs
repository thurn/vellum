// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Tended Garden {3}{G}
//! Creature — Spirit, 4/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}.
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KamiOfTheTendedGarden
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}"))),
            Ability::soulshift(3),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
