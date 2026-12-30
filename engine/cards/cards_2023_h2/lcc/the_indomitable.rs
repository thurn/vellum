// Generated from the card store by `just card header`: notes go below the end marker.
//! The Indomitable {2}{U}{U}
//! Legendary Artifact — Vehicle, 6/6
//!
//! Trample
//! Whenever a creature you control deals combat damage to a player, draw a card.
//! Crew 3
//! You may cast this card from your graveyard as long as you control three or more tapped Pirates
//! and/or Vehicles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Tapped Pirates and/or Vehicles" that you control. One that is both is counted once.
const TAPPED_PIRATES_AND_VEHICLES: Objects = permanents(Filter::All(&[
    Filter::Tapped,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Vehicle),
    ]),
    yours(),
]));

pub static CARD: CardDef = Printed::TheIndomitable
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(creature_you_control()),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        Ability::crew(3),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Count(&TAPPED_PIRATES_AND_VEHICLES),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card();
