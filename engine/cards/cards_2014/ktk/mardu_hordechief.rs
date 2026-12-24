// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Hordechief {2}{W}
//! Creature — Human Warrior, 2/3
//!
//! Raid — When this creature enters, if you attacked this turn, create a 1/1 white Warrior creature
//! token.
// End of the generated card header.
// Provisional (unread ed69a159e75e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mardu Hordechief
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::MarduHordechief
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &WARRIOR, 1))])
    .card()
    .creating(&[&WARRIOR]);
