// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Woe-Reaper {W}
//! Creature — Human Warrior, 2/1
//!
//! Whenever this creature or another Warrior you control enters, you may exile target creature card
//! from a graveyard. If you do, you gain 1 life.
// End of the generated card header.
// Phase draft 11d9e33134fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Warrior),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MarduWoeReaper
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            may(you(), &exile(target())),
            if_then(Condition::Did, &gain_life(you(), 1)),
        ]))])
    .card();
