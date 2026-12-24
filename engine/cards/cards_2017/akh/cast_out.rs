// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Out {3}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 0898aa0a985d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastOut
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::cycling(mana("{W}")),
    ])
    .card();
