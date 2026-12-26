// Generated from the card store by `just card header`: notes go below the end marker.
//! Exoskeletal Armor {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +X/+X, where X is the number of creature cards in all graveyards.
// End of the generated card header.
// Provisional (unread 2d8e33c8f228, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExoskeletalArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Types(Types::CREATURE),
                )),
                PtSigns::Plus,
            )],
        })
        .where_x(),
    ])
    .card();
