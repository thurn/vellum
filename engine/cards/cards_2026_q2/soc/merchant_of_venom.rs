// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Venom {3}{B}
//! Creature — Cat Warlock, 1/1
//!
//! Menace
//! When this creature enters, each player sacrifices a creature of their choice.
//! Whenever a player sacrifices a permanent, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 7e14adb1ae06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MerchantOfVenom
        .keywords(Keywords::MENACE)
        .abilities(
            &[
                when_enters(&sacrifice_chosen(
                    each_player(),
                    Filter::Types(Types::CREATURE),
                    1,
                )),
                Ability::triggered(
                    &const {
                        Trigger::sacrifices(
                            Players::EachPlayer,
                            vellum_card::Subject::A(Filter::Any),
                        )
                    },
                )
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            ],
        )
        .card();
