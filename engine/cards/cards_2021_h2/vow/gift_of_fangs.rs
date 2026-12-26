// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Fangs {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 as long as it's a Vampire. Otherwise, it gets -2/-2.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VAMPIRE: Condition = Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Vampire));

pub static CARD: CardDef = Printed::GiftOfFangs
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(VAMPIRE),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&VAMPIRE)),
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();
