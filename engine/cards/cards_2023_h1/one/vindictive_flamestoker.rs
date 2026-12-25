// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Flamestoker {R}
//! Creature — Phyrexian Wizard, 1/2
//!
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! {6}{R}, Sacrifice this creature: Discard your hand, then draw four cards. This ability costs {1}
//! less to activate for each oil counter on this creature.
// End of the generated card header.
// Provisional (unread 9ce8838c6f97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VindictiveFlamestoker
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::activated(Cost::of(mana("{6}{R}"), &[CostPart::SACRIFICE]))
            .costs_less_by(&Amount::Counters(Objects::This, CounterKind::Oil))
            .effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                draw(you(), 4),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
