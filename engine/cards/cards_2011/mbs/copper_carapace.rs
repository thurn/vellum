// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Carapace {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and can't block.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ae31bd26bcac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperCarapace
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::equip(mana("{3}")),
    ])
    .card();
