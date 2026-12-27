// Generated from the card store by `just card header`: notes go below the end marker.
//! Abundance {2}{G}{G}
//! Enchantment
//!
//! If you would draw a card, you may instead choose land or nonland and reveal cards from the top
//! of your library until you reveal a card of the chosen kind. Put that card into your hand and put
//! all other cards revealed this way on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Abundance
    .abilities(&[
        Ability::replacing(&Replacement::may_replace_draws(Players::You)).effect(&Effect::Choice(
            ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder,
        )),
    ])
    .card();
