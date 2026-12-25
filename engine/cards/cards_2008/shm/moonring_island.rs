// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonring Island
//! Land — Island
//!
//! ({T}: Add {U}.)
//! This land enters tapped.
//! {U}, {T}: Look at the top card of target player's library. Activate only if you control two or
//! more blue permanents.
// End of the generated card header.
// Provisional (unread fc003209817c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonringIsland
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLUE),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::player())
            .effect(&look_at(you(), top_of_library(&target_player(), 1))),
    ])
    .card();
