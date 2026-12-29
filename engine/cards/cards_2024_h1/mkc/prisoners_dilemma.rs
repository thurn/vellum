// Generated from the card store by `just card header`: notes go below the end marker.
//! Prisoner's Dilemma {3}{R}{R}
//! Sorcery
//!
//! Each opponent secretly chooses silence or snitch, then the choices are revealed. If each
//! opponent chose silence, Prisoner's Dilemma deals 4 damage to each of them. If each opponent
//! chose snitch, Prisoner's Dilemma deals 8 damage to each of them. Otherwise, Prisoner's Dilemma
//! deals 12 damage to each opponent who chose silence.
//! Flashback {5}{R}{R}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrisonersDilemma
    .abilities(&[Ability::spell().effect(&Effect::secret_binary(
        ["silence", "snitch"],
        [
            &deal_damage_to(each_opponent(), 4),
            &deal_damage_to(each_opponent(), 8),
        ],
        &deal_damage_to(Players::WithNumber(NumberRank::ChoseFirst), 12),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}{R}"),
        parts: &[],
    }])
    .card();
