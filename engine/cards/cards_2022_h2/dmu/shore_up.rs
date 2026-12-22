// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Up {U}
//! Instant
//!
//! Target creature you control gets +1/+1 and gains hexproof until end of turn. Untap it. (It can't
//! be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft 601d0d7aa636: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
