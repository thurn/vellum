// Generated from the card store by `just card header`: notes go below the end marker.
//! Become the Pilot {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant noncommander creature
//! You control enchanted creature.
//! Enchanted creature gets +2/+2 and can't be blocked unless it's attacking its owner or a
//! permanent its owner controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BecomeThePilot
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Commander),
            creature(),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::UnlessAttackingOwner,
        ))
        .in_paragraph_before(),
    ])
    .card();
