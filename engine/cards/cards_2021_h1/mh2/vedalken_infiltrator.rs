// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Infiltrator {1}{U}
//! Creature — Vedalken Rogue, 1/3
//!
//! This creature can't be blocked.
//! Metalcraft — This creature gets +1/+0 as long as you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 2a6a3ebd94ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenInfiltrator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Metalcraft")])
    .card();
