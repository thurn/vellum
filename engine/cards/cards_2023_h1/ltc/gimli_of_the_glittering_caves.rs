// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimli of the Glittering Caves {2}{R}
//! Legendary Creature — Dwarf Warrior, 1/1
//!
//! Double strike
//! Whenever another legendary creature you control enters, put a +1/+1 counter on Gimli.
//! Whenever Gimli deals combat damage to a player, create a Treasure token.
// End of the generated card header.
// Provisional (unread a63fd23bd33e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::GimliOfTheGlitteringCaves
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
