// Generated from the card store by `just card header`: notes go below the end marker.
//! Madblind Mountain
//! Land — Mountain
//!
//! ({T}: Add {R}.)
//! This land enters tapped.
//! {R}, {T}: Shuffle your library. Activate only if you control two or more red permanents.
// End of the generated card header.
// Provisional (unread ab5ed81d5162, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadblindMountain
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::RED),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&shuffle(you())),
    ])
    .card();
