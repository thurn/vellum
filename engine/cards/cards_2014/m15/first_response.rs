// Generated from the card store by `just card header`: notes go below the end marker.
//! First Response {3}{W}
//! Enchantment
//!
//! At the beginning of each upkeep, if you lost life last turn, create a 1/1 white Soldier creature
//! token.
// End of the generated card header.
// Provisional (unread fbed4ec0000e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: First Response
static SOLDIER: CardDef = Token::SoldierTokenW11CreatureSoldier.card();

pub static CARD: CardDef = Printed::FirstResponse
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeLost, Span::LastTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
