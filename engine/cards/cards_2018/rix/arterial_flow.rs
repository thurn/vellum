// Generated from the card store by `just card header`: notes go below the end marker.
//! Arterial Flow {1}{B}{B}
//! Sorcery
//!
//! Each opponent discards two cards. If you control a Vampire, each opponent loses 2 life and you
//! gain 2 life.
// End of the generated card header.
// Provisional (unread 7adb9e0f36e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArterialFlow
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .effect(&sequence(&[
            discard(each_opponent(), 2),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Vampire),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            ),
        ]))])
    .card();
