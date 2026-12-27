// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle of Wits {3}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have 200 or more cards in your library, you win the
//! game.
// End of the generated card header.
// Provisional (unread 465a98019d2e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleOfWits
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(Zone::Library, &Players::You, Filter::Any)),
                Comparison::AtLeast,
                Amount::Fixed(200),
            ))
            .effect(&win_game(you())),
    ])
    .card();
