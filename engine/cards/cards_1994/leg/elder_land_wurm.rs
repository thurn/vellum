// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Land Wurm {4}{W}{W}{W}
//! Creature — Dragon Wurm, 5/5
//!
//! Defender, trample
//! When this creature blocks, it loses defender.
// End of the generated card header.
// Provisional (unread 924a8ea82f06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderLandWurm
    .keywords(Keywords::DEFENDER.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::LoseKeywords(Keywords::DEFENDER)],
        Duration::Indefinite,
    ))])
    .card();
