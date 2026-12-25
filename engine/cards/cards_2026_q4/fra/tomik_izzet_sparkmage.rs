// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomik, Izzet Sparkmage {1}{R}
//! Legendary Creature — Human Wizard, 1/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! If a source you control would deal noncombat damage to an opponent or a permanent an opponent
//! controls, it deals that much damage plus 1 instead.
// End of the generated card header.
// Provisional (unread 07cdf0e96d1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomikIzzetSparkmage
    .abilities(&[
        Ability::prowess(),
        Ability::replacing(&damage_plus(
            &const {
                DamageMatch {
                    source: Filter::Whose(&Players::You),
                    to: Some(Recipients::Both(
                        Players::EachOpponent,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::EachOpponent),
                        },
                    )),
                    combat: Some(false),
                }
            },
            1,
        )),
    ])
    .card();
