// Generated from the card store by `just card header`: notes go below the end marker.
//! Massacre Girl, Most Wanted {4}{B}
//! Legendary Creature — Human Assassin, 4/4
//!
//! Whenever another creature or planeswalker you control dies, Massacre Girl deals 1 damage to
//! target opponent and you gain 1 life.
//! Whenever an opponent is dealt noncombat damage, put a +1/+1 counter on Massacre Girl.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject, TriggerEvent};

const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

const NONCOMBAT: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Noncombat);

pub static CARD: CardDef = Printed::MassacreGirlMostWanted
    .abilities(&[
        Ability::triggered(&YOURS_DIES)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                deal_damage_to(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::triggered(&NONCOMBAT).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
