// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildborn Preserver {1}{G}
//! Creature — Elf Archer, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Reach (This creature can block creatures with flying.)
//! Whenever another non-Human creature you control enters, you may pay {X}. When you do, put X
//! +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::WildbornPreserver
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
            ])),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();
