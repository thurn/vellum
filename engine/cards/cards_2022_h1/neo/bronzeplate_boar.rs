// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronzeplate Boar {2}{R}
//! Artifact Creature — Equipment Boar, 3/2
//!
//! Trample
//! Equipped creature gets +3/+2 and has trample.
//! Reconfigure {5} ({5}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Phase draft b740c88a299d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeplateBoar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::reconfigure_attach(mana("{5}")),
        Ability::reconfigure_unattach(mana("{5}")),
    ])
    .card();
