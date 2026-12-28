// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil's Thrall {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. If you control a Villain with greater mana
//! value than that creature, gain control of that creature until the end of your next turn instead.
//! Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control a Villain with greater mana value than that creature".
const A_GREATER_VILLAIN: Condition = exists(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Villain),
    Filter::Whose(&Players::You),
    Filter::stat(
        Stat::ManaValue,
        Comparison::MoreThan,
        StatValue::Amount(&Amount::ManaValue(target())),
    ),
])));

pub static CARD: CardDef = Printed::EvilsThrall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            if_else(
                A_GREATER_VILLAIN,
                &modify(
                    target(),
                    &[Modification::Control],
                    Duration::EndOfYourNextTurn,
                ),
                &modify(target(), &[Modification::Control], Duration::EndOfTurn),
            ),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
