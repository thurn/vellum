// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalastria Highborn {B}{B}
//! Creature — Vampire Shaman, 2/2
//!
//! Whenever this creature or another Vampire you control dies, you may pay {B}. If you do, target
//! player loses 2 life and you gain 2 life.
// End of the generated card header.
// Phase draft 16b100caadfa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KalastriaHighborn
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(
                if_you_do(),
                &sequence(&[lose_life(target_player(), 2), gain_life(you(), 2)]),
            ),
        ]))])
    .card();
