// Generated from the card store by `just card header`: notes go below the end marker.
//! Rag Man {2}{B}{B}
//! Creature — Human Minion, 2/1
//!
//! {B}{B}{B}, {T}: Target opponent reveals their hand and discards a creature card at random.
//! Activate only during your turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagMan
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose_at_random(cards_in(Zone::Hand, &target_player(), creature())),
                discard_cards(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
