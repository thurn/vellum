// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Commander Data {2}{U}
//! Legendary Artifact Creature — Android Scientist, 2/2
//!
//! Whenever a player casts a noncreature spell, put a +1/+1 counter on Lieutenant Commander Data.
//! {1}, Remove three counters from among creatures you control: Draw a card.
// End of the generated card header.
// Provisional (unread 5b8a455b37ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::LieutenantCommanderData
        .abilities(&[
            Ability::triggered(&Trigger::casts(each_player(), noncreature()))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::remove_any_counters_among(
                    3,
                    Filter::Types(Types::CREATURE),
                )],
            ))
            .effect(&draw(you(), 1)),
        ])
        .card();
