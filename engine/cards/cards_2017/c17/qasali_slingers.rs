// Generated from the card store by `just card header`: notes go below the end marker.
//! Qasali Slingers {4}{G}
//! Creature — Cat Warrior, 3/5
//!
//! Reach
//! Whenever this creature or another Cat you control enters, you may destroy target artifact or
//! enchantment.
// End of the generated card header.
// Phase draft 1b325fe949ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Cat),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QasaliSlingers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
