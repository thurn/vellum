// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbra Mystic {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! Auras attached to permanents you control have umbra armor. (If an enchanted permanent you
//! control would be destroyed, instead remove all damage from it and destroy an Aura attached to
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PERMANENTS: Objects = permanents(Filter::Whose(&Players::You));

pub static CARD: CardDef = Printed::UmbraMystic
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::AttachedTo(&YOUR_PERMANENTS),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::umbra_armor()])
    .card();
