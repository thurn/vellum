// Generated from the card store by `just card header`: notes go below the end marker.
//! Bear Umbra {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has "Whenever this creature attacks, untap all lands you
//! control."
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread 8d33aab2c48b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BearUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
        Ability::umbra_armor(),
    ])
    .grants(&[whenever_attacks(&Effect::Untap(permanents(Filter::All(
        &[Filter::Types(Types::LAND), Filter::Whose(&Players::You)],
    ))))])
    .card();
