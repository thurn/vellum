// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard's Shield {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3 and can block an additional creature each combat.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanguardsShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::AttachedTo, 1),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::equip(mana("{3}")),
    ])
    .card();
