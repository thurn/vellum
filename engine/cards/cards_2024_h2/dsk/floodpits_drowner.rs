// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodpits Drowner {1}{U}
//! Creature — Merfolk, 2/1
//!
//! Flash
//! Vigilance
//! When this creature enters, tap target creature an opponent controls and put a stun counter on
//! it.
//! {1}{U}, {T}: Shuffle this creature and target creature with a stun counter on it into their
//! owners' libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const CREATURES_THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);
const STUNNED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::WithCounter(Some(CounterKind::Stun)),
]);
const BOTH: Objects = Objects::And(&Objects::This, &Objects::Target(SpecIx::new(0)));

pub static CARD: CardDef = Printed::FloodpitsDrowner
    .keywords(Keywords::FLASH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, CREATURES_THEIRS))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, STUNNED))
            .effect(&shuffle_into(Players::OwnerOf(BOTH), BOTH)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
