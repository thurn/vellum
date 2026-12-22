// Generated from the card store by `just card header`: notes go below the end marker.
//! Oros, the Avenger {3}{R}{W}{B}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do, Oros deals 3
//! damage to each nonwhite creature.
// End of the generated card header.
// Phase draft d35b1078add9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrosTheAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{W}")),
            if_then(
                if_you_do(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Colors(Colors::WHITE)),
                    ]))),
                    amount: Amount::Fixed(3),
                },
            ),
        ])),
    ])
    .card();
