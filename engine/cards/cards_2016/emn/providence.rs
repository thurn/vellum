// Generated from the card store by `just card header`: notes go below the end marker.
//! Providence {5}{W}{W}
//! Sorcery
//!
//! You may reveal this card from your opening hand. If you do, at the beginning of the first
//! upkeep, your life total becomes 26.
//! Your life total becomes 26.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::Providence
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_UPKEEP).effect(&set_life(you(), Amount::Fixed(26))),
        Ability::spell().effect(&set_life(you(), Amount::Fixed(26))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
