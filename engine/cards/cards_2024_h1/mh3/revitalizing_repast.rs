// Generated from the card store by `just card header`: notes go below the end marker.
//! Revitalizing Repast {B/G}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It gains indestructible until end of turn.
//!
//! Old-Growth Grove
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread afad50d7c7e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RevitalizingRepast,
    PrintedShape::RevitalizingRepast,
    &[
        Printed::RevitalizingRepast.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ]))]),
        Printed::OldGrowthGrove.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b01_0100,
                amount: 1,
            }),
        ]),
    ],
);
