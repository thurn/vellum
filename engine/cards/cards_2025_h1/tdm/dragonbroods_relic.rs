// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonbroods' Relic {1}{G}
//! Artifact
//!
//! {T}, Tap an untapped creature you control: Add one mana of any color.
//! {3}{W}{U}{B}{R}{G}, Sacrifice this artifact: Create a 4/4 Dragon creature token named Reliquary
//! Dragon that's all colors. It has flying, lifelink, and "When this token enters, it deals 3
//! damage to any target." Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static RELIQUARY_DRAGON: CardDef = Token::ReliquaryDragon
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[when_enters(&deal_damage_to_any_target(3)).target(&TargetSpec::any_target())])
    .card();

pub static CARD: CardDef = Printed::DragonbroodsRelic
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{3}{W}{U}{B}{R}{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&create_tokens(you(), &RELIQUARY_DRAGON, 1)),
    ])
    .card()
    .creating(&[&RELIQUARY_DRAGON]);
