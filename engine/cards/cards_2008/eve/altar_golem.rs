// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar Golem {7}
//! Artifact Creature — Golem, */*
//!
//! Trample
//! Altar Golem's power and toughness are each equal to the number of creatures on the battlefield.
//! This creature doesn't untap during your untap step.
//! Tap five untapped creatures you control: Untap this creature.
// End of the generated card header.
// Provisional (unread deac99b05a64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AltarGolem
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
                &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(5),
            },
        )]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
