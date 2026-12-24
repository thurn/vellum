// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Elder {1}{G}{G}
//! Creature — Human Druid, 2/1
//!
//! When this creature dies, you may search your library for up to two basic land cards, reveal
//! them, put them into your hand, then shuffle.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread bbe2e5cbc39c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaElder
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&may(
            you(),
            &Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::RevealToHand,
            },
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
