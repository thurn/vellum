// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat-Gator {6}{B}
//! Creature — Fish Crocodile, 3/2
//!
//! Lifelink
//! When this creature enters, it deals damage equal to the number of Swamps you control to any
//! target.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CatGator
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            yours(),
        ]))),
    })
    .target(&TargetSpec::any_target())])
    .card();
