// Generated from the card store by `just card header`: notes go below the end marker.
//! Crippling Blight {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 and can't block.
// End of the generated card header.
// Provisional (unread 52bef2da053f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CripplingBlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
