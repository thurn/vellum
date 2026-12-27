// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate Smasher {3}
//! Artifact — Equipment
//!
//! This Equipment can be attached only to a creature with toughness 4 or greater.
//! Equipped creature gets +3/+0 and has trample.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GateSmasher
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::OfPermanents {
                permanents: this(),
                rule: PermanentRule::AttachedOnlyTo(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    toughness_at_least(4),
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
        Ability::equip(mana("{3}")),
    ])
    .card();
