// Generated from the card store by `just card header`: notes go below the end marker.
//! Skaab Wrangler {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Tap three untapped creatures you control: Tap target creature.
// End of the generated card header.
// Provisional (unread 17b85e3690c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SkaabWrangler
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
