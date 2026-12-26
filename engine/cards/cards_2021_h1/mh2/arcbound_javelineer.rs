// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Javelineer {W}
//! Artifact Creature — Soldier, 0/1
//!
//! {T}, Remove X +1/+1 counters from this creature: It deals X damage to target attacking or
//! blocking creature.
//! Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1
//! counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread d206a27696d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundJavelineer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_x(CounterKind::PlusOne),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::X,
        }),
        Ability::modular(1),
        Ability::modular_dies(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
