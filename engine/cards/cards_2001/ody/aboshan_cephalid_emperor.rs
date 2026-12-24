// Generated from the card store by `just card header`: notes go below the end marker.
//! Aboshan, Cephalid Emperor {4}{U}{U}
//! Legendary Creature — Octopus Noble, 3/3
//!
//! Tap an untapped Octopus you control: Tap target permanent.
//! {U}{U}{U}: Tap all creatures without flying.
// End of the generated card header.
// Provisional (unread 66b41470c06a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AboshanCephalidEmperor
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Octopus),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target())),
        Ability::activated(Cost::mana(mana("{U}{U}{U}"))).effect(&Effect::Tap(permanents(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))),
    ])
    .card();
