// Generated from the card store by `just card header`: notes go below the end marker.
//! O-Naginata {1}
//! Artifact — Equipment
//!
//! This Equipment can be attached only to a creature with power 3 or greater.
//! Equipped creature gets +3/+0 and has trample.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ONaginata
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::OfPermanents {
                permanents: this(),
                rule: PermanentRule::AttachedOnlyTo(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_least(3),
                ])),
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
