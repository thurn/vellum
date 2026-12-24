// Generated from the card store by `just card header`: notes go below the end marker.
//! Bofur, Reliable Guardian {W}
//! Legendary Creature — Dwarf Scout, 1/1
//!
//! Lifelink
//!
//! Concerted Care {1}{W}
//! Instant — Adventure
//!
//! Target artifact or creature you control gains hexproof and indestructible until end of turn.
//! (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 3c44cc4b1da6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BofurReliableGuardian,
    PrintedShape::BofurReliableGuardian,
    &[
        Printed::BofurReliableGuardian.keywords(Keywords::LIFELINK),
        Printed::ConcertedCare.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ))]),
    ],
);
