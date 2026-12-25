// Generated from the card store by `just card header`: notes go below the end marker.
//! Monica Rambeau {2}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Flying, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of
//! turn.)
//! {2}{R}{W}{W}: Transform Monica Rambeau. Activate only as a sorcery.
//!
//! Photon, Living Light {2}{R}{W}{W}
//! Legendary Creature — Elemental Hero, 4/4
//!
//! Flying, hexproof, prowess
//! Whenever you cast a noncreature spell, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread b3e63da60178, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MonicaRambeau,
    PrintedShape::MonicaRambeau,
    &[
        Printed::MonicaRambeau
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::prowess(),
                Ability::activated(Cost::mana(mana("{2}{R}{W}{W}")))
                    .as_a_sorcery()
                    .effect(&transform(this())),
            ]),
        Printed::PhotonLivingLight
            .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
            .abilities(&[
                Ability::prowess(),
                Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
                    &add_counters(
                        Objects::Other(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        CounterKind::PlusOne,
                        1,
                    ),
                ),
            ]),
    ],
);
