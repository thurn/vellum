// Generated from the card store by `just card header`: notes go below the end marker.
//! Arnyn, Deathbloom Botanist {2}{B}
//! Legendary Creature — Vampire Druid, 2/2
//!
//! Deathtouch
//! Whenever a creature you control with power or toughness 1 or less dies, target opponent loses 2
//! life and you gain 2 life.
// End of the generated card header.
// Phase draft 991855ccfdf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::AnyOf(&[power_at_most(1), toughness_at_most(1)]),
    ])),
);

pub static CARD: CardDef = Printed::ArnynDeathbloomBotanist
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
