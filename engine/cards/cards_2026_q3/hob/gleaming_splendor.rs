// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleaming Splendor {1}{W}
//! Enchantment
//!
//! Whenever an opponent draws their second card each turn, you create a Treasure token.
//! {2}{W}: Two target players each draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GleamingSplendor
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
            .effect(&draw(target_player(), 1)),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
