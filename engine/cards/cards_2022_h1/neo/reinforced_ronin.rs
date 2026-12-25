// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinforced Ronin {R}
//! Artifact Creature — Human Samurai, 2/2
//!
//! Haste
//! At the beginning of your end step, return this creature to its owner's hand.
//! Channel — {1}{R}, Discard this card: Draw a card.
// End of the generated card header.
// Provisional (unread 15840bd2955f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReinforcedRonin
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&return_to_hand(this())),
        Ability::channel(mana("{1}{R}")).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
