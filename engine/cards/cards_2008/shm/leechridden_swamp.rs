// Generated from the card store by `just card header`: notes go below the end marker.
//! Leechridden Swamp
//! Land — Swamp
//!
//! ({T}: Add {B}.)
//! This land enters tapped.
//! {B}, {T}: Each opponent loses 1 life. Activate only if you control two or more black permanents.
// End of the generated card header.
// Provisional (unread 375164faba03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeechriddenSwamp
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLACK),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
