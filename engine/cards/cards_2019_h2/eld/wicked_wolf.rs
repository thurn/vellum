// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Wolf {2}{G}{G}
//! Creature — Wolf, 3/3
//!
//! When this creature enters, it fights up to one target creature you don't control.
//! Sacrifice a Food: Put a +1/+1 counter on this creature. It gains indestructible until end of
//! turn. Tap it.
// End of the generated card header.
// Provisional (unread 7d6c6193b0cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickedWolf
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))]))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .card();
