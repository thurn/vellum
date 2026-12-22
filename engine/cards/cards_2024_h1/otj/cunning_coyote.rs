// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Coyote {1}{R}
//! Creature — Coyote, 2/2
//!
//! Haste
//! When this creature enters, another target creature you control gets +1/+1 and gains haste until
//! end of turn.
//! Plot {1}{R} (You may pay {1}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft cbf2e3cb9719: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningCoyote
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::plot(mana("{1}{R}")),
    ])
    .card();
