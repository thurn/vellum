// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki, the Deceiver {1}{U}{B}{R}
//! Legendary Creature — God Sorcerer Villain, 4/4
//!
//! Whenever Loki attacks, create a tapped and attacking token that's a copy of another target
//! Villain you control, except it isn't legendary and it's an Illusion in addition to its other
//! types. Sacrifice that token at the beginning of the next end step.
//! Whenever one or more Villains you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::LokiTheDeceiver
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Villain),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copies_arriving(
                    you(),
                    target(),
                    Amount::Fixed(1),
                    Some(ExceptIx::new(0)),
                    &Arrival::attacking(each_opponent()),
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::That(ReferenceNoun::Token)),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Illusion),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Loki draws once when several Villains attack")
                .interaction(&["Ghost, Spectral Saboteur"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Loki, the Deceiver",
                        "Ghost, Spectral Saboteur",
                        "Glamorous Grapplers",
                    ],
                )
                .library(P0, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, "Loki, the Deceiver"),
                    Action::choose(P0, DecisionKind::Attacker, "Ghost, Spectral Saboteur"),
                    Action::choose(P0, DecisionKind::Attacker, "Glamorous Grapplers"),
                    Action::choose(P0, DecisionKind::Target, "Glamorous Grapplers"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 8,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Library,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
