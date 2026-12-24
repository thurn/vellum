// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Sentry {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! Whenever another creature you control dies, you may transform this creature.
//!
//! Thraben Militia
//! Creature — Human Soldier, 5/4
//!
//! Trample
// End of the generated card header.
// Provisional (unread 415382f6c195, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::ThrabenSentry,
    PrintedShape::ThrabenSentry,
    &[
        Printed::ThrabenSentry
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &transform(this())))]),
        Printed::ThrabenMilitia.keywords(Keywords::TRAMPLE),
    ],
);
