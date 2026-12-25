// Generated from the card store by `just card header`: notes go below the end marker.
//! Wreath of Geists {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +X/+X, where X is the number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread dc669e39f221, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreathOfGeists
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                PtSigns::Plus,
            )],
        })
        .where_x(),
    ])
    .card();
