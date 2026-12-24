// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora, Behemoth Beckoner {2}{G/U}
//! Legendary Planeswalker — Kiora, loyalty 7
//!
//! Whenever a creature you control with power 4 or greater enters, draw a card.
//! −1: Untap target permanent.
// End of the generated card header.
// Provisional (unread 3b8d32353b93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::KioraBehemothBeckoner
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Untap(target())),
    ])
    .card();
