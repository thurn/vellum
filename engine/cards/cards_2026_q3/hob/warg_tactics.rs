// Generated from the card store by `just card header`: notes go below the end marker.
//! Warg Tactics {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with flying.
//! • Put a +1/+1 counter on target creature you control. It gains trample and hexproof until end of
//! turn. (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WargTactics
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE.union(Keywords::HEXPROOF),
                    )],
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::permanent(Filter::All(&[creature(), yours()]))],
        ),
    ]))])
    .card();
