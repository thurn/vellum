// Generated from the card store by `just card header`: notes go below the end marker.
//! Runaway Boulder {6}
//! Artifact
//!
//! Flash
//! When this artifact enters, it deals 6 damage to target creature an opponent controls.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e7e5398eb312, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunawayBoulder
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
