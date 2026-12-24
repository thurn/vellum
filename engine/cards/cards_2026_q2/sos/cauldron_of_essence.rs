// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron of Essence {1}{B}{G}
//! Artifact
//!
//! Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
//! {1}{B}{G}, {T}, Sacrifice a creature: Return target creature card from your graveyard to the
//! battlefield. Activate only as a sorcery.
// End of the generated card header.
// Phase draft aab605e6523b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CauldronOfEssence
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of(
            mana("{1}{B}{G}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
