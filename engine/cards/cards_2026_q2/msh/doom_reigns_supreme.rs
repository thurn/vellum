// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Reigns Supreme {1}{B}
//! Enchantment — Plan
//!
//! Whenever a Villain you control enters, each opponent loses 1 life and you gain 1 life. Put a
//! plan counter on this enchantment.
//! When the fifth plan counter is put on this enchantment, sacrifice it. When you do, target
//! opponent exiles the top five cards of their library. You may cast up to two spells from among
//! the exiled cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DoomReignsSupreme
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            5,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 5)),
                may_cast_up_to_free(you(), those(), 2),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
