// Generated from the card store by `just card header`: notes go below the end marker.
//! Makindi Patrol {2}{W}
//! Creature — Human Knight Ally, 2/3
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control gain
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 012e19ffee5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MakindiPatrol
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::VIGILANCE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
