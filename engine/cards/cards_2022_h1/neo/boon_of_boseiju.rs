// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of Boseiju {1}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is the greatest mana value among
//! permanents you control. Untap it.
// End of the generated card header.
// Phase draft 39fcc0f3424d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfBoseiju
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
                    &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
                )],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
