// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Bladetrap {3}
//! Artifact
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! {2}, Sacrifice this artifact: It deals 2 damage to each attacking creature without flying.
// End of the generated card header.
// Provisional (unread 8955724cd9c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninBladetrap
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
