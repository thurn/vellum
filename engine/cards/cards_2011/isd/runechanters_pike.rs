// Generated from the card store by `just card header`: notes go below the end marker.
//! Runechanter's Pike {2}
//! Artifact — Equipment
//!
//! Equipped creature has first strike and gets +X/+0, where X is the number of instant and sorcery
//! cards in your graveyard.
//! Equip {2}
// End of the generated card header.
// Provisional (unread ce4a4c1cdacb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunechantersPike
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::pt_by(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
            ],
        })
        .where_x(),
        Ability::equip(mana("{2}")),
    ])
    .card();
