// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudstone Curio {3}
//! Artifact
//!
//! Whenever a nonartifact permanent you control enters, you may return another permanent you
//! control that shares a permanent type with it to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SharedQuality, Subject, TriggerEvent};

const PERMANENT_TYPE: &[SharedQuality] = &[SharedQuality::PermanentType];

pub static CARD: CardDef = Printed::CloudstoneCurio
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    Filter::Whose(&Players::You),
                ])),
            )
        },
    )
    .effect(&sequence(&[
        may_choose(
            you(),
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
                Filter::SharesOneOf(&PERMANENT_TYPE, &Objects::TriggeredOn),
            ])),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURIO: &str = Card::CloudstoneCurio;
    const BEARS: &str = Prop::GreenCreature;
    const KINDRED_ARTIFACT: &str = Card::CloakAndDagger;
    const KINDRED_ENCHANTMENT: &str = Card::BoggartShenanigans;

    pub const SCENARIOS: &[Scenario] = &[
        // Kindred is a card type, but none of the six permanent types (see CR 110.4).
        Scenario::new("Cloudstone Curio offers no permanent that shares only kindred")
            .interaction(&[KINDRED_ARTIFACT, KINDRED_ENCHANTMENT])
            .battlefield(
                P0,
                &[
                    CURIO,
                    KINDRED_ARTIFACT,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[KINDRED_ENCHANTMENT])
            .actions(&[
                ME.casts(KINDRED_ENCHANTMENT),
                Resolve,
                stack(1),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Battlefield, KINDRED_ARTIFACT, 1),
                ME.has(Zone::Battlefield, KINDRED_ENCHANTMENT, 1),
            ]),
        // What entered is read as it last was (see CR 608.2h).
        Scenario::new("Cloudstone Curio reads the types of a creature that left in response")
            .battlefield(
                P0,
                &[
                    CURIO,
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[BEARS])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                stack(1),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                Resolve,
                ME.yes(),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Battlefield, Prop::Flier, 1),
            ]),
    ];
}
