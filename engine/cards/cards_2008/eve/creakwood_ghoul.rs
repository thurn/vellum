// Generated from the card store by `just card header`: notes go below the end marker.
//! Creakwood Ghoul {4}{B}
//! Creature — Plant Zombie, 3/3
//!
//! {B/G}{B/G}: Exile target card from a graveyard. You gain 1 life.
// End of the generated card header.
// Provisional (unread 53fb7a5dda56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreakwoodGhoul
    .abilities(&[Ability::activated(Cost::mana(mana("{B/G}{B/G}")))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&sequence(&[exile(target()), gain_life(you(), 1)]))])
    .card();
