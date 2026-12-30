// Generated from the card store by `just card header`: notes go below the end marker.
//! Ludevic, Necro-Alchemist {1}{U}{R}
//! Legendary Creature — Human Wizard, 1/4
//!
//! At the beginning of each player's end step, that player may draw a card if a player other than
//! you lost life this turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If a player other than you lost life this turn".
const AN_OPPONENT_LOST_LIFE: Condition = Condition::Compare(
    Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::LudevicNecroAlchemist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&if_then(
            AN_OPPONENT_LOST_LIFE,
            &may(that_player(), &draw(that_player(), 1)),
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
