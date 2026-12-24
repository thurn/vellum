// Generated from the card store by `just card header`: notes go below the end marker.
//! Growth-Chamber Guardian {1}{G}
//! Creature — Elf Crab Warrior, 2/2
//!
//! {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Whenever one or more +1/+1 counters are put on this creature, you may search your library for a
//! card named Growth-Chamber Guardian, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f7894b0ea821, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrowthChamberGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::Adapt(2)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::Named("Growth-Chamber Guardian"),
                Found::RevealToHand,
            ),
        )),
    ])
    .card();
