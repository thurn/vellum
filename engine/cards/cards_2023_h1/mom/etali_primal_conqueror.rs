// Generated from the card store by `just card header`: notes go below the end marker.
//! Etali, Primal Conqueror {5}{R}{R}
//! Legendary Creature — Elder Dinosaur, 7/7
//!
//! Trample
//! When Etali enters, each player exiles cards from the top of their library until they exile a
//! nonland card. You may cast any number of spells from among the nonland cards exiled this way
//! without paying their mana costs.
//! {9}{G/P}: Transform Etali. Activate only as a sorcery.
//!
//! Etali, Primal Sickness
//! Legendary Creature — Phyrexian Elder Dinosaur, 11/11
//!
//! Trample, indestructible
//! Whenever Etali deals combat damage to a player, they get that many poison counters. (A player
//! with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player exiles cards from the top of their library until they exile a nonland card."
static EXILE_TO_NONLAND: Effect = Effect::ExileUntil {
    player: that_player(),
    matching: ExileMatch::Card {
        filter: nonland(),
        below: None,
    },
    when_found: &sequence(&[]),
};

pub static CARD: CardDef = card_with_shape(
    Card::EtaliPrimalConqueror,
    PrintedShape::EtaliPrimalConqueror,
    &[
        Printed::EtaliPrimalConqueror
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                when_enters(&sequence(&[
                    for_each_player(each_player(), &EXILE_TO_NONLAND),
                    Effect::MayCast {
                        player: you(),
                        card: Objects::Matching(
                            &Objects::Those,
                            Filter::Not(&Filter::Types(Types::LAND)),
                        ),
                        terms: &CastTerms::FREE,
                        free_below: None,
                        copy: false,
                        face: CastFace::Up,
                        within_x: false,
                        any_number: true,
                        instead: None,
                    },
                ])),
                Ability::activated(Cost::mana(mana("{G/P}{9}")))
                    .as_a_sorcery()
                    .effect(&transform(this())),
            ]),
        Printed::EtaliPrimalSickness
            .keywords(Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE))
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
                    &Effect::AddPlayerCounters {
                        player: that_player(),
                        kind: CounterKind::Poison,
                        count: Amount::Carried,
                    },
                ),
            ]),
    ],
);
