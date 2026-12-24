// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Trickster {U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Flash
//! When this creature enters, tap target creature an opponent controls. It loses all abilities
//! until end of turn.
// End of the generated card header.
// Provisional (unread 7109f56d5f89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkTrickster
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
