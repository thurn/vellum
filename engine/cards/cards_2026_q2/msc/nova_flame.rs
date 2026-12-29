// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Flame {X}{2}{R}{R}
//! Sorcery
//!
//! Put X +1/+1 counters on target creature you control. It deals damage equal to its power to each
//! other creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovaFlame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            damage_from(
                target(),
                &Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&target())),
                ]))),
                Amount::Power(target()),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
