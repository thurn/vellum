// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempting Wurm {1}{G}
//! Creature — Wurm, 5/5
//!
//! When this creature enters, each opponent may put any number of artifact, creature, enchantment,
//! and/or land cards from their hand onto the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptingWurm
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            each_opponent(),
            &may_choose_hidden(
                that_player(),
                cards_in(
                    Zone::Hand,
                    &that_player(),
                    Filter::Types(
                        Types::ARTIFACT
                            .union(Types::CREATURE)
                            .union(Types::ENCHANTMENT)
                            .union(Types::LAND),
                    ),
                ),
                Prompt::new(Purpose::Look)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]))])
    .card();
