// Generated from the card store by `just card header`: notes go below the end marker.
//! Bugenhagen, Wise Elder {1}{G}
//! Legendary Creature — Human Shaman, 1/3
//!
//! Reach
//! At the beginning of your upkeep, if you control a creature with power 7 or greater, draw a card.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft cfd0d8717e7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BugenhagenWiseElder
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        power_at_least(7),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
