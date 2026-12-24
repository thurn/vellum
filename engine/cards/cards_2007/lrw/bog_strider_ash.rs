// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog-Strider Ash {3}{G}
//! Creature — Treefolk Shaman, 2/4
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! Whenever a player casts a Goblin spell, you may pay {G}. If you do, you gain 2 life.
// End of the generated card header.
// Provisional (unread f9f0ef3bfcf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogStriderAsh
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Subtype(Subtype::Goblin),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{G}")),
        if_then(if_you_do(), &gain_life(you(), 2)),
    ]))])
    .card();
