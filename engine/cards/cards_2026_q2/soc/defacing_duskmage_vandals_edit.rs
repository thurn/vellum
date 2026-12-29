// Generated from the card store by `just card header`: notes go below the end marker.
//! Defacing Duskmage {W}{B}
//! Creature — Dog Warlock, 2/2
//!
//! Deathtouch
//! Whenever an opponent draws their second card each turn, this creature becomes prepared. (While
//! it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Vandal's Edit {1}{W}{B}
//! Instant
//!
//! Draw two cards. Each player loses 2 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DefacingDuskmageVandalsEdit,
    PrintedShape::DefacingDuskmage,
    &[
        Printed::DefacingDuskmage
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::triggered(
                &const { Trigger::draws_nth(Players::EachOpponent, 2) },
            )
            .effect(&Effect::SetPrepared {
                objects: this(),
                prepared: true,
            })]),
        Printed::VandalsEdit.abilities(&[
            Ability::spell().effect(&sequence(&[draw(you(), 2), lose_life(each_player(), 2)]))
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
