// Generated from the card store by `just card header`: notes go below the end marker.
//! Valiant Changeling {5}{W}{W}
//! Creature — Shapeshifter, 3/3
//!
//! This spell costs {1} less to cast for each creature type among creatures you control. This
//! effect can't reduce the amount of mana this spell costs by more than {5}.
//! Changeling (This card is every creature type.)
//! Double strike
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValiantChangeling
    .keywords(Keywords::CHANGELING.union(Keywords::DOUBLE_STRIKE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::AtMost(
            5,
            &Amount::Distinct(
                Quality::CreatureType,
                &permanents(Filter::All(&[creature(), yours()])),
            ),
        )),
    ))
    .on_the_stack()])
    .card();
