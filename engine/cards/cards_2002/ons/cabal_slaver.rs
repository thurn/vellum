// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Slaver {2}{B}
//! Creature — Human Cleric, 2/1
//!
//! Whenever a Goblin deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Provisional (unread ecd014f94a27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CabalSlaver
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Goblin)),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&discard(that_player(), 1))])
    .card();
