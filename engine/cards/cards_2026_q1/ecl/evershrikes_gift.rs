// Generated from the card store by `just card header`: notes go below the end marker.
//! Evershrike's Gift {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has flying.
//! {1}{W}, Blight 2: Return this card from your graveyard to your hand. Activate only as a sorcery.
//! (To blight 2, put two -1/-1 counters on a creature you control.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvershrikesGift
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::blight(2)]))
            .in_graveyard()
            .as_a_sorcery()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
