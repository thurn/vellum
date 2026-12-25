// Generated from the card store by `just card header`: notes go below the end marker.
//! Joel, Resolute Survivor {3}{B}{G}
//! Legendary Creature — Human Survivor, 4/4
//!
//! Menace
//! Whenever a creature token dies, put a +1/+1 counter on Joel and draw a card. This ability
//! triggers only once each turn.
//! Partner—Survivors (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (unread 7f6ee5b9eb32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::JoelResoluteSurvivor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ])),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
