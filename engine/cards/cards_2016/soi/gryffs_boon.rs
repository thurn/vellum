// Generated from the card store by `just card header`: notes go below the end marker.
//! Gryff's Boon {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has flying.
//! {3}{W}: Return this card from your graveyard to the battlefield attached to target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GryffsBoon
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
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .as_a_sorcery()
            .in_graveyard()
            .target(&TargetSpec::creature())
            .effect(&put_onto_attached(
                &onto_battlefield(this()),
                &Filter::OneOf(&target()),
            )),
    ])
    .card();
