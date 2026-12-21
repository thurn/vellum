// Generated from the card store by `just card header`: notes go below the end marker.
//! Channeler Initiate {1}{G}
//! Creature — Human Druid, 3/4
//!
//! When this creature enters, put three -1/-1 counters on target creature you control.
//! {T}, Remove a -1/-1 counter from this creature: Add one mana of any color.
// End of the generated card header.
// Phase draft d9ca14720174: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChannelerInitiate
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 3)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::MinusOne)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
