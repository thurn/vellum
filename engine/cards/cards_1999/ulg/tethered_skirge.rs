// Generated from the card store by `just card header`: notes go below the end marker.
//! Tethered Skirge {2}{B}
//! Creature — Phyrexian Imp, 2/2
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability, you lose 1 life.
// End of the generated card header.
// Provisional (unread edea5f0d53a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetheredSkirge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .effect(&lose_life(you(), 1)),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();
