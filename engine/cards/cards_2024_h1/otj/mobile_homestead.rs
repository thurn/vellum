// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobile Homestead {2}
//! Artifact — Vehicle, 3/3
//!
//! This Vehicle has haste as long as you control a Mount.
//! Whenever this Vehicle attacks, look at the top card of your library. If it's a land card, you
//! may put it onto the battlefield tapped.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAY_PUT_LAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::MobileHomestead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Mount),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        whenever_attacks(&dig_choose(you(), 1, &MAY_PUT_LAND, LibraryRest::Top)),
        Ability::crew(2),
    ])
    .card();
