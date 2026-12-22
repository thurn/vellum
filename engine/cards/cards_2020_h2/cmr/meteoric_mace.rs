// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteoric Mace {4}{R}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+0 and has trample.
//! Equip {4}
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft ae6561ef0470: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteoricMace
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::cascade(),
        Ability::equip(mana("{4}")),
    ])
    .card();
