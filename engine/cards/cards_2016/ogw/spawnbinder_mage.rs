// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnbinder Mage {3}{W}
//! Creature — Human Wizard Ally, 2/4
//!
//! Cohort — {T}, Tap an untapped Ally you control: Tap target creature.
// End of the generated card header.
// Provisional (unread 2f0ab97286bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SpawnbinderMage
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
