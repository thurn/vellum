// Generated from the card store by `just card header`: notes go below the end marker.
//! Slayer's Cleaver {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+1 and must be blocked by an Eldrazi if able.
//! Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlayersCleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::RequireBlock {
                attackers: Objects::AttachedTo,
                blockers: &Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Subtype(Subtype::Eldrazi),
                },
            },
            when: When::AsUsual,
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
