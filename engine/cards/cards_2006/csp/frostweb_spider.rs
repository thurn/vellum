// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostweb Spider {2}{G}
//! Snow Creature — Spider, 1/3
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever this creature blocks a creature with flying, put a +1/+1 counter on this creature at
//! end of combat.
// End of the generated card header.
// Provisional (unread 13b92d8b8c02, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::FrostwebSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
