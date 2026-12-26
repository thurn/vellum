// Generated from the card store by `just card header`: notes go below the end marker.
//! Elegant Entourage {3}{G}
//! Creature — Elf Druid, 4/4
//!
//! Alliance — Whenever another creature you control enters, target creature other than this
//! creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ElegantEntourage
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
