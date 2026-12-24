// Generated from the card store by `just card header`: notes go below the end marker.
//! Leech Gauntlet {1}{B}
//! Artifact Creature — Equipment Leech, 2/2
//!
//! Lifelink
//! Equipped creature has lifelink.
//! Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Phase draft e5f6350ec4a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeechGauntlet
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::reconfigure_attach(mana("{4}")),
        Ability::reconfigure_unattach(mana("{4}")),
    ])
    .card();
