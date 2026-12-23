// Generated from the card store by `just card header`: notes go below the end marker.
//! Garland, Knight of Cornelia {B}{R}
//! Legendary Creature — Human Knight, 3/2
//!
//! Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may
//! put it into your graveyard.)
//! {3}{B}{B}{R}{R}: Return this card from your graveyard to the battlefield transformed. Activate
//! only as a sorcery.
//!
//! Chaos, the Endless
//! Legendary Creature — Demon, 5/5
//!
//! Flying
//! When Chaos dies, put it on the bottom of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GarlandKnightOfCornelia,
    PrintedShape::GarlandKnightOfCornelia,
    &[
        Printed::GarlandKnightOfCornelia.abilities(&[
            Ability::triggered(&const { Trigger::casts(Players::You, noncreature()) })
                .effect(&surveil(you(), 1)),
            Ability::activated(Cost::mana(mana("{3}{B}{B}{R}{R}")))
                .as_a_sorcery()
                .in_graveyard()
                .effect(&return_transformed(this())),
        ]),
        Printed::ChaosTheEndless
            .keywords(Keywords::FLYING)
            .abilities(
                &[Ability::triggered(&Trigger::DIES).effect(&put_into_library(
                    Objects::TriggeredOnIn(Zone::Graveyard),
                    LibraryPosition::Bottom,
                ))],
            ),
    ],
);
