// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast into Darkness {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -2/-0 and can't block.
// End of the generated card header.
// Provisional (unread 9d486f08b964, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastIntoDarkness
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
