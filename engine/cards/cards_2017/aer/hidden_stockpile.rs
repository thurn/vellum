// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Stockpile {W}{B}
//! Enchantment
//!
//! Revolt — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, create a 1/1 colorless Servo artifact creature token.
//! {1}, Sacrifice a creature: Scry 1.
// End of the generated card header.
// Provisional (unread 1555207f6492, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hidden Stockpile
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::HiddenStockpile
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .revolt()
            .effect(&create_tokens(you(), &SERVO, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&scry(you(), 1)),
    ])
    .card()
    .creating(&[&SERVO]);
