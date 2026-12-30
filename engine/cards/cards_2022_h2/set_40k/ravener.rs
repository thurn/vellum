// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravener {X}{G}{U}
//! Creature — Tyranid, 0/0
//!
//! Flash
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! When this creature enters, target creature attacks target opponent this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Target creature attacks target opponent this turn if able."
static ATTACKS_TARGET_OPPONENT: RuleChange = RuleChange {
    players: Players::Target(SpecIx::new(1)),
    what: Governed::AttacksPlayerIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Ravener
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        when_enters(&change_rule(&ATTACKS_TARGET_OPPONENT, Duration::EndOfTurn))
            .targeting(&[TargetSpec::creature(), TargetSpec::opponent()]),
    ])
    .card();
