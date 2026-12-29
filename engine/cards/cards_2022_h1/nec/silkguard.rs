// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkguard {X}{G}
//! Instant
//!
//! Put a +1/+1 counter on each of up to X target creatures you control.
//! Auras, Equipment, and modified creatures you control gain hexproof until end of turn.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Silkguard
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_amount(
            &Amount::X,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::Equipment),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Modified]),
                    ]),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
