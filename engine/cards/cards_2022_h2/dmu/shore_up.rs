// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Up {U}
//! Instant
//!
//! Target creature you control gets +1/+1 and gains hexproof until end of turn. Untap it. (It can't
//! be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 601d0d7aa636, rulings, ui): `just set debt` says what is left to settle.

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
