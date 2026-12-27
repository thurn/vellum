// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Approach {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -X/-X, where X is the number of creature cards in its controller's
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsApproach
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &controller_of(Objects::AttachedTo),
                    creature(),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &controller_of(Objects::AttachedTo),
                    creature(),
                )),
                PtSigns::Minus,
            )],
        })
        .where_x(),
    ])
    .card();
