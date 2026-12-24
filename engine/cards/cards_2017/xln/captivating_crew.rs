// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Crew {3}{R}
//! Creature — Human Pirate, 4/3
//!
//! {3}{R}: Gain control of target creature an opponent controls until end of turn. Untap that
//! creature. It gains haste until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 969d34f83999, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptivatingCrew
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .as_a_sorcery()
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
