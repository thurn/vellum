// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Tactics {W}{B}
//! Instant
//!
//! Exile target creature. If you don't control a Human, you lose life equal to that creature's
//! toughness.
// End of the generated card header.
// Provisional (unread 8a84254ccedd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Human),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &Effect::LoseLife {
                    player: you(),
                    amount: Amount::Toughness(target()),
                },
            ),
        ]))])
    .card();
