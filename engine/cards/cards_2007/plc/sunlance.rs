// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunlance {W}
//! Sorcery
//!
//! Sunlance deals 3 damage to target nonwhite creature.
// End of the generated card header.
// Provisional (unread c4db85535dd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunlance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::WHITE)),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
