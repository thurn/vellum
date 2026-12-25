// Generated from the card store by `just card header`: notes go below the end marker.
//! Elusive Otter {U}
//! Creature — Otter, 1/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Creatures with power less than this creature's power can't block it.
//!
//! Grove's Bounty {X}{G}
//! Sorcery — Adventure
//!
//! Distribute X +1/+1 counters among any number of target creatures you control. (Then exile this
//! card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = card_with_shape(
    Card::ElusiveOtter,
    PrintedShape::ElusiveOtter,
    &[
        Printed::ElusiveOtter.abilities(&[
            Ability::prowess(),
            Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
        ]),
        Printed::GrovesBounty.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to_x(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::X,
                },
            })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
