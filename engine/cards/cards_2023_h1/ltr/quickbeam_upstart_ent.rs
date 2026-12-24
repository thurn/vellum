// Generated from the card store by `just card header`: notes go below the end marker.
//! Quickbeam, Upstart Ent {4}{G}{G}
//! Legendary Creature — Treefolk, 5/6
//!
//! Whenever Quickbeam or another Treefolk you control enters, up to two target creatures each get
//! +2/+2 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 81c7719363f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Treefolk),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QuickbeamUpstartEnt
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
