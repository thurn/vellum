// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha, Sword of Hope {2}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! First strike
//! Whenever you cast an Equipment spell or a spell that targets a creature you control, draw a
//! card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread a05380c7b20a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::DanithaSwordOfHope
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .card();
