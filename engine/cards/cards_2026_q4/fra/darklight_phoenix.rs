// Generated from the card store by `just card header`: notes go below the end marker.
//! Darklight Phoenix {3}{B}
//! Creature — Phoenix, 3/2
//!
//! Flying, haste
//! At the beginning of combat on your turn, if two or more creatures died this turn, return this
//! card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread e5c483240922, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarklightPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&return_to_battlefield(this())),
    ])
    .card();
