// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Alley Denizen {B}
//! Creature — Vampire Rogue, 1/1
//!
//! Whenever another black creature you control enters, target creature gains intimidate until end
//! of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color
//! with it.)
// End of the generated card header.
// Phase draft 3335e6ed4700: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLACK),
    ])),
);

pub static CARD: CardDef = Printed::ShadowAlleyDenizen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INTIMIDATE)],
            Duration::EndOfTurn,
        ))])
    .card();
