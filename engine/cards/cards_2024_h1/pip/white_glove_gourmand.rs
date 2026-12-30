// Generated from the card store by `just card header`: notes go below the end marker.
//! White Glove Gourmand {2}{W}{B}
//! Creature — Human Noble, 2/2
//!
//! When this creature enters, create two 1/1 white Human Soldier creature tokens.
//! At the beginning of your end step, if another Human died under your control this turn, create a
//! Food token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

// Token printings as made by: White Glove Gourmand
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

// The source is on the battlefield as this is read, so any Human that died is another one.
const A_HUMAN_DIED: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Human))),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::WhiteGloveGourmand
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&A_HUMAN_DIED)
            .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER, &FOOD]);
