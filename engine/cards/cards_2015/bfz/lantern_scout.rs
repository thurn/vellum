// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Scout {2}{W}
//! Creature — Human Scout Ally, 3/2
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control gain
//! lifelink until end of turn.
// End of the generated card header.
// Provisional (unread a9f2f92dcf96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LanternScout
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::LIFELINK)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
