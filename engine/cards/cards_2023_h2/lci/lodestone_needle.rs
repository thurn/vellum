// Generated from the card store by `just card header`: notes go below the end marker.
//! Lodestone Needle {1}{U}
//! Artifact
//!
//! Flash
//! When this artifact enters, tap up to one target artifact or creature and put two stun counters
//! on it.
//! Craft with artifact {2}{U} ({2}{U}, Exile this artifact, Exile another artifact you control or
//! an artifact card from your graveyard: Return this card transformed under its owner's control.
//! Craft only as a sorcery.)
//!
//! Guidestone Compass
//! Artifact
//!
//! {1}, {T}: Target creature you control explores. Activate only as a sorcery. (Reveal the top card
//! of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on
//! that creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LodestoneNeedle,
    PrintedShape::LodestoneNeedle,
    &[
        Printed::LodestoneNeedle
            .keywords(Keywords::FLASH)
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::up_to_one(
                        TargetKind::Permanent,
                        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    ))
                    .effect(&sequence(&[
                        Effect::Tap(target()),
                        add_counters(target(), CounterKind::Stun, 2),
                    ])),
                Ability::craft(Cost::of(
                    mana("{2}{U}"),
                    &CostPart::craft(Chosen::materials(
                        Filter::Types(Types::ARTIFACT),
                        Measure::Count(1),
                    )),
                )),
            ]),
        Printed::GuidestoneCompass.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&explore(target()))]),
    ],
);
