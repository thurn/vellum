// Generated from the card store by `just card header`: notes go below the end marker.
//! Tataru Taru {1}{W}
//! Legendary Creature — Dwarf Advisor, 0/3
//!
//! When Tataru Taru enters, you draw a card and target opponent may draw a card.
//! Scions' Secretary — Whenever an opponent draws a card, if it isn't that player's turn, create a
//! tapped Treasure token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TataruTaru
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 1),
            may(target_player(), &draw(target_player(), 1)),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::triggered(&Trigger::draws(each_opponent()))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&create_tapped_tokens(you(), &TREASURE, 1))
            .triggers_once_each_turn(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Scions' Secretary")])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
