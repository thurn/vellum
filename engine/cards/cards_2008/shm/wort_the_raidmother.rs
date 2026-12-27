// Generated from the card store by `just card header`: notes go below the end marker.
//! Wort, the Raidmother {4}{R/G}{R/G}
//! Legendary Creature — Goblin Shaman, 3/3
//!
//! When Wort enters, create two 1/1 red and green Goblin Warrior creature tokens.
//! Each red or green instant or sorcery spell you cast has conspire. (As you cast the spell, you
//! may tap two untapped creatures you control that share a color with it. When you do, copy it and
//! you may choose new targets for the copy.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN_WARRIOR: CardDef = Token::GoblinWarriorToken.card();

pub static CARD: CardDef = Printed::WortTheRaidmother
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN_WARRIOR, 2)),
        Ability::rule_change(&RuleChange::spells_have_conspire(Filter::All(&[
            Filter::Colors(Colors::RED.union(Colors::GREEN)),
            instant_or_sorcery(),
        ]))),
    ])
    .card()
    .creating(&[&GOBLIN_WARRIOR]);
