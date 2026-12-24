// Generated from the card store by `just card header`: notes go below the end marker.
//! Magic Damper {U}
//! Instant
//!
//! Target creature you control gets +1/+1 and gains hexproof until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread fee637940829, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagicDamper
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
