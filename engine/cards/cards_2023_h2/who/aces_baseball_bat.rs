// Generated from the card store by `just card header`: notes go below the end marker.
//! Ace's Baseball Bat {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! As long as equipped creature is attacking, it has first strike and must be blocked by a Dalek if
//! able.
//! Equip legendary creature {1}
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHILE_IT_ATTACKS: Condition = Condition::Is(Objects::AttachedTo, Filter::Attacking);

/// "Equip legendary creature": a legendary creature you control.
static LEGENDARY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]))];

pub static CARD: CardDef = Printed::AcesBaseballBat
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(WHILE_IT_ATTACKS),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::RequireBlock {
                attackers: Objects::AttachedTo,
                blockers: &Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Subtype(Subtype::Dalek),
                },
            },
            when: When::AsUsual,
        })
        .only_if(&WHILE_IT_ATTACKS)
        .in_paragraph_before(),
        Ability::equip_quality(&LEGENDARY_CREATURE, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();
