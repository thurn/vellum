// Generated from the card store by `just card header`: notes go below the end marker.
//! Pashalik Mons {2}{R}
//! Legendary Creature — Goblin Warrior, 2/2
//!
//! Whenever Pashalik Mons or another Goblin you control dies, Pashalik Mons deals 1 damage to any
//! target.
//! {3}{R}, Sacrifice a Goblin: Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 5bf24f5cbe67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Pashalik Mons
static GOBLIN: CardDef = Token::GoblinToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PashalikMons
    .abilities(&[
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
        ))
        .effect(&create_tokens(you(), &GOBLIN, 2)),
    ])
    .card()
    .creating(&[&GOBLIN]);
