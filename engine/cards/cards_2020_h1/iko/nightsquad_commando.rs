// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightsquad Commando {2}{B}
//! Creature — Human Soldier, 2/3
//!
//! When this creature enters, if you attacked this turn, create a 1/1 white Human Soldier creature
//! token.
// End of the generated card header.
// Provisional (unread e262f5a352c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nightsquad Commando
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::NightsquadCommando
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
