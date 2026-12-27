// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling the Pilgrim {1}{R}
//! Legendary Creature — Elemental Shaman, 1/1
//!
//! {1}{R}: Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this
//! turn, remove all +1/+1 counters from Ashling, and it deals that much damage to each creature and
//! each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshlingThePilgrim
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &sequence(&[
                    remove_all_counters_of_kind_from_this(CounterKind::PlusOne),
                    Effect::DealDamage {
                        to: Recipients::Both(Players::EachPlayer, permanents(creature())),
                        amount: Amount::ThatMany,
                    },
                ]),
            ),
        ])),
    ])
    .card();
