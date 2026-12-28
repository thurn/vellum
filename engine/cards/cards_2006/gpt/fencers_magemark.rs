// Generated from the card store by `just card header`: notes go below the end marker.
//! Fencer's Magemark {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Creatures you control that are enchanted get +1/+1 and have first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_FILTER: Filter =
    Filter::All(&[creature(), yours(), Filter::Enchanted { ours: false }]);
const ENCHANTED: Objects = permanents(ENCHANTED_FILTER);

pub static CARD: CardDef = Printed::FencersMagemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: ENCHANTED,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
