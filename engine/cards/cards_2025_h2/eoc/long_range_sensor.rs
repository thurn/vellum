// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Range Sensor {2}{R}
//! Artifact
//!
//! Whenever you attack a player, put a charge counter on this artifact.
//! {1}, Remove two charge counters from this artifact: Discover 4. Activate only as a sorcery.
//! (Exile cards from the top of your library until you exile a nonland card with mana value 4 or
//! less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom
//! in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player());

const DISCOVER_4: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::LongRangeSensor
    .abilities(&[
        Ability::triggered(&YOU_ATTACK_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_n(CounterKind::Charge, 2)],
        ))
        .as_a_sorcery()
        .effect(&DISCOVER_4),
    ])
    .card();

