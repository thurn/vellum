// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruce Banner {U}
//! Legendary Creature — Human Scientist Hero, 1/1
//!
//! {X}{X}, {T}: Draw X cards. Activate only as a sorcery.
//! {2}{R}{R}{G}{G}: Transform Bruce Banner. Activate only as a sorcery.
//!
//! The Incredible Hulk {2}{R}{R}{G}{G}
//! Legendary Creature — Gamma Berserker Hero, 8/8
//!
//! Reach, trample
//! Enrage — Whenever The Incredible Hulk is dealt damage, put a +1/+1 counter on him. If he's
//! attacking, untap him and there is an additional combat phase after this phase.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BruceBanner,
    PrintedShape::BruceBanner,
    &[
        Printed::BruceBanner.abilities(&[
            Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&Effect::Draw {
                    player: you(),
                    count: Amount::X,
                }),
            Ability::activated(Cost::mana(mana("{2}{R}{R}{G}{G}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::TheIncredibleHulk
            .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
            .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
                .enrage()
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    if_then(
                        Condition::Is(this(), Filter::Attacking),
                        &sequence(&[
                            Effect::Untap(this()),
                            Effect::Turn(TurnEffect::AdditionalPhases {
                                after: TurnPhase::Combat,
                                phases: &[TurnPhase::Combat],
                                only: None,
                            }),
                        ]),
                    ),
                ]))]),
    ],
);
