// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigapede {3}{G}{G}
//! Creature — Insect, 6/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! At the beginning of your upkeep, if this card is in your graveyard, you may discard a card. If
//! you do, return this card to your hand.
// End of the generated card header.
// Provisional (unread da827dfd2edf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigapede
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .effect(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
