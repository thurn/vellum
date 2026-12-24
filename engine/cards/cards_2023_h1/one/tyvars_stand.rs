// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyvar's Stand {X}{G}
//! Instant
//!
//! Target creature you control gets +X/+X and gains hexproof and indestructible until end of turn.
//! (It can't be the target of spells or abilities your opponents control. Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 9c31d6c39424, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyvarsStand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::pt_by(&Amount::X, &Amount::X, PtSigns::Plus),
                Modification::AddKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
