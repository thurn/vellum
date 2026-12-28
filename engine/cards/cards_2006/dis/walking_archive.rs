// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Archive {3}
//! Artifact Creature — Golem, 1/1
//!
//! Defender (This creature can't attack.)
//! This creature enters with a +1/+1 counter on it.
//! At the beginning of each player's upkeep, that player draws a card for each +1/+1 counter on
//! this creature.
//! {2}{W}{U}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread dd371d257c39, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingArchive
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::Draw {
                player: that_player(),
                count: Amount::Counters(Objects::This, CounterKind::PlusOne),
            },
        ),
        Ability::activated(Cost::mana(mana("{2}{W}{U}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
