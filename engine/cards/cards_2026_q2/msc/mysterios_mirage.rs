// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterio's Mirage {2}{U}
//! Enchantment
//!
//! At the beginning of your end step, if you discarded a card this turn, create a 3/3 blue Illusion
//! Villain creature token.
// End of the generated card header.
// Provisional (unread 1f8d8aee3b52, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mysterio's Mirage
static ILLUSION_VILLAIN: CardDef = Token::IllusionVillainToken.card();

pub static CARD: CardDef = Printed::MysteriosMirage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &ILLUSION_VILLAIN, 1)),
    ])
    .card()
    .creating(&[&ILLUSION_VILLAIN]);
