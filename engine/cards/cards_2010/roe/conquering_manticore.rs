// Generated from the card store by `just card header`: notes go below the end marker.
//! Conquering Manticore {4}{R}{R}
//! Creature — Manticore, 5/5
//!
//! Flying
//! When this creature enters, gain control of target creature an opponent controls until end of
//! turn. Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (unread e800b7c80838, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConqueringManticore
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
