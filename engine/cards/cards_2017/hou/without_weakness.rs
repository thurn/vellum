// Generated from the card store by `just card header`: notes go below the end marker.
//! Without Weakness {1}{B}
//! Instant
//!
//! Target creature you control gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 2149ece0cb7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WithoutWeakness
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
