// Generated from the card store by `just card header`: notes go below the end marker.
//! Heronblade Elite {2}{G}
//! Creature — Human Warrior, 1/1
//!
//! Vigilance
//! Whenever another Human you control enters, put a +1/+1 counter on this creature.
//! {T}: Add X mana of any one color, where X is this creature's power.
// End of the generated card header.
// Provisional (unread f776c8dcbcd8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HeronbladeElite
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Power(Objects::This))],
        )
        .where_x(),
    ])
    .card();
