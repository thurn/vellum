// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Phantasm {1}{U}{U}
//! Creature — Spirit, 4/6
//!
//! This creature can't be blocked.
//! When this creature enters, target opponent creates five 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 625eb8e89130: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hunted Phantasm
use vellum_card::SpecIx;
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::HuntedPhantasm
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(Players::Target(SpecIx::new(0)), &GOBLIN, 5)),
    ])
    .card()
    .creating(&[&GOBLIN]);
