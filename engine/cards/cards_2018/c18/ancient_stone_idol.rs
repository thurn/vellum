// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Stone Idol {10}
//! Artifact Creature — Golem, 12/12
//!
//! Flash
//! This spell costs {1} less to cast for each attacking creature.
//! Trample
//! When this creature dies, create a 6/12 colorless Construct artifact creature token with trample.
// End of the generated card header.
// Provisional (unread 262f0a37c913, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ancient Stone Idol
static CONSTRUCT: CardDef = Token::ConstructTokenC612.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::AncientStoneIdol
    .keywords(Keywords::FLASH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &CONSTRUCT, 1)),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
