// Generated from the card store by `just card header`: notes go below the end marker.
//! Shacklegeist {1}{U}
//! Creature — Spirit, 2/2
//!
//! Flying
//! This creature can block only creatures with flying.
//! Tap two untapped Spirits you control: Tap target creature you don't control.
// End of the generated card header.
// Provisional (unread 0a14f053a610, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::Shacklegeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&Effect::Tap(target())),
    ])
    .card();
