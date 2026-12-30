// Generated from the card store by `just card header`: notes go below the end marker.
//! Prize Pig {1}{G}
//! Creature — Boar, 0/3
//!
//! Whenever you gain life, put that many ribbon counters on this creature. Then if there are three
//! or more ribbon counters on this creature, remove those counters and untap it.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RIBBONS: Amount = Amount::Counters(Objects::This, CounterKind::Ribbon);

const REMOVE_AND_UNTAP: Effect = sequence(&[
    remove_all_counters_of_kind(&Objects::This, CounterKind::Ribbon),
    Effect::Untap(Objects::This),
]);

pub static CARD: CardDef = Printed::PrizePig
    .abilities(&[
        Ability::triggered(&Trigger::gains_life(Players::You)).effect(&sequence(&[
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::Ribbon,
                count: Amount::Carried,
            },
            if_then(
                Condition::Compare(RIBBONS, Comparison::AtLeast, Amount::Fixed(3)),
                &REMOVE_AND_UNTAP,
            ),
        ])),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
