// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mary Janes {3}{R}
//! Legendary Creature — Human Bard Performer, 3/3
//!
//! This spell costs {1} less to cast for each creature that attacked this turn.
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread b774cbbe7108, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMaryJanes
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackedThisTurn,
        ])))),
    ))
    .on_the_stack()])
    .card();
