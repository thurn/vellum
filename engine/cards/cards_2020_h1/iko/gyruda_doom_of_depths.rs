// Generated from the card store by `just card header`: notes go below the end marker.
//! Gyruda, Doom of Depths {4}{U/B}{U/B}
//! Legendary Creature — Demon Kraken, 6/6
//!
//! Companion — Your starting deck contains only cards with even mana values. (If this card is your
//! chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
//! When Gyruda enters, each player mills four cards. Put a creature card with an even mana value
//! from among the milled cards onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GyrudaDoomOfDepths
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Any,
            has: mana_value_even(),
        }),
        when_enters(&sequence(&[
            mill(each_player(), 4),
            choose(
                you(),
                Objects::Matching(&those(), Filter::All(&[creature(), mana_value_even()])),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
