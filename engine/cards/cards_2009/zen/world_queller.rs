// Generated from the card store by `just card header`: notes go below the end marker.
//! World Queller {3}{W}{W}
//! Creature — Avatar, 4/4
//!
//! At the beginning of your upkeep, you may choose a card type. If you do, each player sacrifices a
//! permanent of their choice of that type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldQueller
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                choose_value(you(), ChosenKind::CardType),
                sacrifice_chosen(
                    Players::EachPlayer,
                    Filter::Chosen(ChosenKind::CardType),
                    1,
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
