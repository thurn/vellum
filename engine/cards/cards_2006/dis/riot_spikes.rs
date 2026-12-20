// Generated from the card store by `just card header`: notes go below the end marker.
//! Riot Spikes {B/R}
//! Enchantment — Aura
//!
//! ({B/R} can be paid with either {B} or {R}.)
//! Enchant creature
//! Enchanted creature gets +2/-1.
// End of the generated card header.
// Phase draft 64e9373d1936: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiotSpikes
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -1)],
        }),
    ])
    .card();
