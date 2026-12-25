// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Sandsprinter {1}{R}{R}
//! Creature — Lizard Warrior, 4/1
//!
//! Trample, haste
//! At the beginning of the end step, return this creature to its owner's hand. (Return it only if
//! it's on the battlefield.)
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e9788c234422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSandsprinter
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
        Ability::cycling(mana("{R}")),
    ])
    .card();
