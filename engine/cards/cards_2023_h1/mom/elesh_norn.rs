// Generated from the card store by `just card header`: notes go below the end marker.
//! Elesh Norn {2}{W}{W}
//! Legendary Creature — Phyrexian Praetor, 3/5
//!
//! Vigilance
//! Whenever a source an opponent controls deals damage to you or a permanent you control, that
//! source's controller loses 2 life unless they pay {1}.
//! {2}{W}, Sacrifice three other creatures: Exile Elesh Norn, then return it to the battlefield
//! transformed under its owner's control. Activate only as a sorcery.
//!
//! The Argent Etchings
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Incubate 2 five times, then transform all Incubator tokens you control.
//! II — Creatures you control get +1/+1 and gain double strike until end of turn.
//! III — Destroy all other permanents except for artifacts, lands, and Phyrexians. Exile this Saga,
//! then return it to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = card_with_shape(
    Card::EleshNorn,
    PrintedShape::EleshNorn,
    &[
        Printed::EleshNorn
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::triggered(&Trigger::deals_damage_to_or_permanent(
                    vellum_card::Subject::A(Filter::Whose(&Players::EachOpponent)),
                    Players::You,
                    false,
                ))
                .effect(&unless_pays(
                    &lose_life(Players::ControllerOf(Objects::TriggeredOn), 2),
                    Players::ControllerOf(Objects::TriggeredOn),
                    mana("{1}"),
                )),
                Ability::activated(Cost::of(
                    mana("{2}{W}"),
                    &[CostPart::Chosen(
                        CostAction::Sacrifice,
                        Chosen {
                            zone: Zone::Battlefield,
                            filter: Filter::Types(Types::CREATURE),
                            other: true,
                            measure: Measure::Count(3),
                        },
                    )],
                ))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ]),
        Printed::TheArgentEtchings.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                do_times(
                    &Amount::Fixed(5),
                    &Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))),
                ),
                transform(permanents(Filter::All(&[
                    Filter::Token,
                    Filter::Subtype(Subtype::Incubator),
                    Filter::Whose(&Players::You),
                ]))),
            ])),
            Ability::chapter(2).effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
            Ability::chapter(3).effect(&sequence(&[
                destroy(Objects::Other(&permanents(Filter::Not(&Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT.union(Types::LAND)),
                    Filter::Subtype(Subtype::Phyrexian),
                ]))))),
                exile(this()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: Some(Players::You),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
        ]),
    ],
)
.creating(&[&crate::tokens::INCUBATOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NORN: &str = Card::EleshNorn;
    const ETCHINGS: &str = "The Argent Etchings";
    const PHYREXIAN_TOKEN: &str = "Phyrexian Token";
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Elesh Norn takes 2 life from an opponent who cannot pay {1}")
            .interaction(&[SHOCK])
            .battlefield(P0, &[NORN])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[SHOCK])
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
                THEM.life(18),
            ]),
        Scenario::new("Elesh Norn takes nothing from an opponent who pays {1}")
            .interaction(&[SHOCK])
            .battlefield(P0, &[NORN])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[SHOCK])
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                THEM.yes(),
                ME.life(18),
                THEM.life(20),
            ]),
        Scenario::new("The Argent Etchings makes five Phyrexians with its first chapter")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[Permanent::new(NORN)
                    .transformed()
                    .counters(CounterKind::Lore, 0)],
            )
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(PHYREXIAN_TOKEN, 5),
                ME.token_pt(PHYREXIAN_TOKEN, 2, 2),
            ]),
        Scenario::new("Its third chapter spares artifacts and lands and returns Elesh Norn")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[Permanent::new(NORN)
                    .transformed()
                    .counters(CounterKind::Lore, 2)],
            )
            .permanents(P1, &[Permanent::new(Prop::Flier).tapped()])
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::Artifact, Card::Island])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 0),
                THEM.controls(Prop::Artifact, 1),
                THEM.controls(Card::Island, 1),
                ME.controls(ETCHINGS, 0),
                ME.controls(NORN, 1),
            ]),
    ];
}
