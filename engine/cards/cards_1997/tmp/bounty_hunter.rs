// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty Hunter {2}{B}{B}
//! Creature — Human Archer Minion, 2/2
//!
//! {T}: Put a bounty counter on target nonblack creature.
//! {T}: Destroy target creature with a bounty counter on it.
// End of the generated card header.
// Provisional (unread 475e2b9cbe12, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyHunter
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Bounty, 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::Bounty),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
