// Generated from the card store by `just card header`: notes go below the end marker.
//! Liesa, Shroud of Dusk {2}{W}{W}{B}
//! Legendary Creature — Angel, 5/5
//!
//! Rather than pay {2} for each previous time you've cast this spell from the command zone this
//! game, pay 2 life that many times.
//! Flying, lifelink
//! Whenever a player casts a spell, they lose 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiesaShroudOfDusk
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::commander_tax_paid_in_life(2),
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&lose_life(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
