// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Conscription {8}
//! Kindred Enchantment — Eldrazi Aura
//!
//! Enchant creature
//! Enchanted creature gets +10/+10 and has trample and annihilator 2. (Whenever it attacks,
//! defending player sacrifices two permanents of their choice.)
// End of the generated card header.
// Provisional (unread b10176ee2014, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldraziConscription
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(10, 10),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::annihilator(2)])
    .card();
