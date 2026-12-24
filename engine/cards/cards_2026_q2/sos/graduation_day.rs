// Generated from the card store by `just card header`: notes go below the end marker.
//! Graduation Day {W}
//! Enchantment
//!
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1
//! counter on target creature you control.
// End of the generated card header.
// Provisional (unread ff00496a56ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::GraduationDay
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
