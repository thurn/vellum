// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Tiller {3}{G}{G}
//! Creature — Spike, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
//! {2}, Remove a +1/+1 counter from this creature: Target land becomes a 2/2 creature that's still
//! a land. Put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread d8e3ae9d89d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeTiller
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::Indefinite,
            ),
            add_counters(target(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
