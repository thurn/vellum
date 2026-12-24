// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Cutthroat {1}{B}
//! Creature — Dauthi Minion, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {1}{B}, {T}: Destroy target creature with shadow.
// End of the generated card header.
// Provisional (unread 796d482ab627, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiCutthroat
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::SHADOW),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
