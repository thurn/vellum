// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Purpose {1}{U}
//! Enchantment — Plan
//!
//! Whenever a creature you control connives, put a +1/+1 counter on that creature and a plan
//! counter on this enchantment.
//! When the sixth plan counter is put on this enchantment, sacrifice it. If you do, exile the top
//! four cards of your library. You may cast any number of spells from among them without paying
//! their mana costs. Put the rest into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousPurpose
    .abilities(&[
        Ability::triggered(&Trigger::connives(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            6,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            if_then(
                Condition::Did,
                &sequence(&[
                    exile(top_of_library(&Players::You, 4)),
                    Effect::MayCast {
                        player: you(),
                        card: those(),
                        terms: &CastTerms::FREE,
                        free_below: None,
                        copy: false,
                        face: CastFace::Up,
                        within_x: false,
                        any_number: true,
                        instead: None,
                    },
                    return_to_hand(Objects::ExiledThisWay),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
