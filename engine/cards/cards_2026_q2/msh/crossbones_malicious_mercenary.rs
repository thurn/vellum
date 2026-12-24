// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossbones, Malicious Mercenary {3}{B}
//! Legendary Creature — Human Mercenary Villain, 3/3
//!
//! Deathtouch
//! Whenever another Villain you control enters, put a +1/+1 counter on Crossbones. He deals 2
//! damage to each opponent. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread e93a30a06493, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrossbonesMaliciousMercenary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ]))])
    .card();
