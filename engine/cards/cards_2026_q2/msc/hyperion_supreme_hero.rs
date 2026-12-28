// Generated from the card store by `just card header`: notes go below the end marker.
//! Hyperion, Supreme Hero {4}{W}{W}{W}
//! Legendary Creature — Eternal Hero, 7/7
//!
//! Flash
//! Flying
//! If a source would deal damage to you or a Hero you control, prevent all but 1 of that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyperionSupremeHero
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement::prevents_all_but(
        &DamageMatch {
            to: Some(Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Whose(&Players::You),
                    ]),
                },
            )),
            ..DamageMatch::ANY
        },
        1,
    ))])
    .card();
