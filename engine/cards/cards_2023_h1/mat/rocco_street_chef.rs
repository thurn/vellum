// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocco, Street Chef {R}{G}{W}
//! Legendary Creature — Elf Druid, 2/4
//!
//! At the beginning of your end step, each player exiles the top card of their library. Until your
//! next end step, each player may play the card they exiled this way.
//! Whenever a player plays a land from exile or casts a spell from exile, you put a +1/+1 counter
//! on target creature and create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::RoccoStreetChef
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_player(
            Players::EachPlayer,
            &sequence(&[
                exile(top_of_library(&that_player(), 1)),
                permit_cast(
                    that_player(),
                    those(),
                    Duration::UntilYourNextEndStep,
                    CastTerms::PLAIN.played(),
                ),
            ]),
        )),
        Ability::triggered(&Trigger::plays_from(Players::EachPlayer, ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                create_tokens(you(), &FOOD, 1),
            ])),
    ])
    .card()
    .creating(&[&FOOD]);
