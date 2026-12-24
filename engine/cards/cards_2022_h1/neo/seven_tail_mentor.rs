// Generated from the card store by `just card header`: notes go below the end marker.
//! Seven-Tail Mentor {3}{W}
//! Creature — Fox Samurai, 2/3
//!
//! When this creature enters or dies, put a +1/+1 counter on target creature or Vehicle you
//! control.
// End of the generated card header.
// Provisional (unread 643256d998f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = add_counters(target(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::SevenTailMentor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
