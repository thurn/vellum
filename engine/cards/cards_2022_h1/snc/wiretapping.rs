// Generated from the card store by `just card header`: notes go below the end marker.
//! Wiretapping {4}{U}
//! Enchantment
//!
//! Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! Whenever you draw your first card during each of your draw steps, draw a card. Then if you have
//! nine or more cards in hand, you may play the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wiretapping
    .abilities(&[
        Ability::hideaway(5),
        Ability::triggered(&Trigger::draws(Players::You).first_in_draw_step()).effect(&sequence(
            &[
                draw(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&hand_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(9),
                    ),
                    &may_play_free(you(), Objects::ExiledWithThis),
                ),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
