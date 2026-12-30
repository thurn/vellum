// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronzebeak Foragers {3}{W}
//! Creature — Dinosaur, 3/4
//!
//! When this creature enters, for each opponent, exile up to one target nonland permanent that
//! player controls until this creature leaves the battlefield.
//! {X}{W}: Put target card with mana value X exiled with this creature into its owner's graveyard.
//! You gain X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzebeakForagers
    .abilities(&[
        when_enters(&exile_until_this_leaves(target()))
            .target(&TargetSpec::permanent(nonland()).for_each_opponent()),
        Ability::activated(Cost::mana(mana("{X}{W}")))
            .target(&TargetSpec::exiled_with_this(mana_value_is_x()))
            .effect(&sequence(&[
                put_into_graveyard(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::X,
                },
            ])),
    ])
    .card();
