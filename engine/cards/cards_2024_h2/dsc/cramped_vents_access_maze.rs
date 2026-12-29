// Generated from the card store by `just card header`: notes go below the end marker.
//! Cramped Vents {3}{B}
//! Enchantment — Room
//!
//! When you unlock this door, this Room deals 6 damage to target creature an opponent controls. You
//! gain life equal to the excess damage dealt this way.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Access Maze {5}{B}{B}
//! Enchantment — Room
//!
//! Once during each of your turns, you may cast a spell from your hand by paying life equal to its
//! mana value rather than paying its mana cost.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::CrampedVentsAccessMaze,
    &halves(
        Printed::CrampedVents.abilities(&[when_unlocked(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ExcessDamage(target()),
            },
        ]))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))]),
        Printed::AccessMaze.abilities(&[Ability::rule_change(
            &RuleChange::life_for_mana_value_once(Filter::Any, ZoneSet::HAND),
        )]),
    ),
));
