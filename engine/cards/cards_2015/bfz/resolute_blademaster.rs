// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Blademaster {3}{R}{W}
//! Creature — Human Soldier Ally, 2/2
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control gain
//! double strike until end of turn.
// End of the generated card header.
// Provisional (unread ae77a92cf725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ResoluteBlademaster
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
