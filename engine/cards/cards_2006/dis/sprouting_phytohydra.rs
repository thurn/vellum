// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Phytohydra {4}{G}
//! Creature — Plant Hydra, 0/2
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt damage, you may create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread e3468f10317d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SproutingPhytohydra
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .effect(&may(you(), &create_copy(you(), this())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
