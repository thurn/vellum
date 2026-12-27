// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramroller {3}
//! Artifact Creature — Juggernaut, 2/3
//!
//! This creature attacks each combat if able.
//! This creature gets +2/+0 as long as you control another artifact.
// End of the generated card header.
// Provisional (unread 5a47ffa8262f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ramroller
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
