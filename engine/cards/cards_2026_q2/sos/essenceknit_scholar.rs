// Generated from the card store by `just card header`: notes go below the end marker.
//! Essenceknit Scholar {B}{B/G}{G}
//! Creature — Dryad Warlock, 3/1
//!
//! When this creature enters, create a 1/1 black and green Pest creature token with "Whenever this
//! token attacks, you gain 1 life."
//! At the beginning of your end step, if a creature died under your control this turn, draw a card.
// End of the generated card header.
// Provisional (unread 82af40ab9395, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Essenceknit Scholar
static PEST: CardDef = Token::PestToken
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::EssenceknitScholar
    .abilities(&[
        when_enters(&create_tokens(you(), &PEST, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&PEST]);
