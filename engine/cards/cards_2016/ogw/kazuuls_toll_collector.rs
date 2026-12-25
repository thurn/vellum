// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul's Toll Collector {2}{R}
//! Creature — Ogre Warrior, 3/2
//!
//! {0}: Attach target Equipment you control to this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 96af6a8b36cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KazuulsTollCollector
    .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&attach(target(), this()))])
    .card();
