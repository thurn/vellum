// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapseep Forest
//! Land — Forest
//!
//! ({T}: Add {G}.)
//! This land enters tapped.
//! {G}, {T}: You gain 1 life. Activate only if you control two or more green permanents.
// End of the generated card header.
// Provisional (unread 41954985a7b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapseepForest
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::GREEN),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&gain_life(you(), 1)),
    ])
    .card();
