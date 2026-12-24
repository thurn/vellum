// Generated from the card store by `just card header`: notes go below the end marker.
//! McCoy, Not a Bricklayer {3}{G}{W}
//! Legendary Creature — Human Doctor, 0/4
//!
//! Whenever McCoy or another Doctor you control enters, put a +1/+1 counter on each creature you
//! control.
//! Creatures you control with counters on them have lifelink.
// End of the generated card header.
// Provisional (unread 69c631d399f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Doctor),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MccoyNotABricklayer
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();
