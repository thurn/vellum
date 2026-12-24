// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Jackal {2}{B}
//! Creature — Dauthi Jackal, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {B}{B}, Sacrifice this creature: Destroy target blocking creature.
// End of the generated card header.
// Provisional (unread 0586e45a9e8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiJackal
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
