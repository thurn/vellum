// Generated from the card store by `just card header`: notes go below the end marker.
//! Vortex Runner {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! As long as you control eight or more lands, this creature gets +1/+0 and can't be blocked.
// End of the generated card header.
// Provisional (unread 560b43a313e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VortexRunner
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .in_paragraph_before(),
    ])
    .card();
