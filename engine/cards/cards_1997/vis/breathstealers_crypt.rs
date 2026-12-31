// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathstealer's Crypt {2}{U}{B}
//! Enchantment
//!
//! If a player would draw a card, instead they draw a card and reveal it. If it's a creature card,
//! that player discards it unless they pay 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathstealersCrypt
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::EachPlayer)).effect(&sequence(&[
            draw(that_player(), 1),
            reveal(those()),
            if_then(
                Condition::CardIs(those(), creature()),
                &unless(
                    &discard_cards(those()),
                    that_player(),
                    Cost::of_parts(&[CostPart::Life(3)]),
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
