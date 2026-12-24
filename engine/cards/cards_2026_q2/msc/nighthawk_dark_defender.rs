// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthawk, Dark Defender {1}{W}
//! Legendary Creature — Human Hero, 2/1
//!
//! Flying
//! Whenever Nighthawk or another Hero you control enters, target creature gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 0d0af0ae3038, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NighthawkDarkDefender
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
