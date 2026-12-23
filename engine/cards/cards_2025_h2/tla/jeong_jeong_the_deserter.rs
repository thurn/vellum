// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeong Jeong, the Deserter {2}{R}
//! Legendary Creature — Human Rebel Ally, 2/3
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Exhaust — {3}: Put a +1/+1 counter on Jeong Jeong. When you next cast a Lesson spell this turn,
//! copy it and you may choose new targets for the copy. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeongJeongTheDeserter
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::mana(mana("{3}")))
            .exhaust()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                delay(2),
            ])),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Subtype(Subtype::Lesson)).next_this_turn(),
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
