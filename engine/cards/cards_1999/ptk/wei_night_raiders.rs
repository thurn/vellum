// Generated from the card store by `just card header`: notes go below the end marker.
//! Wei Night Raiders {2}{B}{B}
//! Creature — Human Soldier, 2/2
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Whenever this creature deals damage to an opponent, that player discards a card.
// End of the generated card header.
// Provisional (unread d275d8828a1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeiNightRaiders
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&discard(that_player(), 1))])
    .card();
