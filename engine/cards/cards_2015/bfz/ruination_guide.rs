// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruination Guide {2}{U}
//! Creature — Eldrazi Drone, 3/2
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! Other colorless creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread cd832e7f2f2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinationGuide
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::INGEST,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
