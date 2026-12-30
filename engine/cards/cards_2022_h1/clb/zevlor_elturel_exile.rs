// Generated from the card store by `just card header`: notes go below the end marker.
//! Zevlor, Elturel Exile {1}{U}{B}{R}
//! Legendary Creature — Tiefling Warrior, 4/2
//!
//! Haste
//! {2}, {T}: When you next cast an instant or sorcery spell that targets only a single opponent or
//! a single permanent an opponent controls this turn, for each other opponent, choose that player
//! or a permanent they control, copy that spell, and the copy targets the chosen player or
//! permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A single opponent or a single permanent an opponent controls".
const AN_OPPONENT_OR_THEIRS: Recipients = Recipients::Both(
    each_opponent(),
    permanents(Filter::Whose(&Players::EachOpponent)),
);

const AIMED_AT_ONE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &AN_OPPONENT_OR_THEIRS,
            only: true,
        },
    ]),
)
.next_this_turn();

pub static CARD: CardDef = Printed::ZevlorElturelExile
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&delay(1)),
        Ability::triggered(&AIMED_AT_ONE)
            .effect(&Effect::OnStack(StackEffect::CopyForOtherOpponents)),
    ])
    .card();
