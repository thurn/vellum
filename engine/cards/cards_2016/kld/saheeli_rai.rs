// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli Rai {1}{U}{R}
//! Legendary Planeswalker — Saheeli, loyalty 3
//!
//! +1: Scry 1. Saheeli Rai deals 1 damage to each opponent.
//! −2: Create a token that's a copy of target artifact or creature you control, except it's an
//! artifact in addition to its other types. That token gains haste. Exile it at the beginning of
//! the next end step.
//! −7: Search your library for up to three artifact cards with different names, put them onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheeliRai
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            scry(you(), 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(3, those()),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&Effect::Search {
            player: you(),
            filter: Filter::Types(Types::ARTIFACT),
            count: Amount::Fixed(3),
            found: Found::DifferentNamesOntoBattlefield,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (2, Reference::That(ReferenceNoun::Token)),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAHEELI: &str = Card::SaheeliRai;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Saheeli Rai +1 scries before dealing 1 damage to each opponent")
            .battlefield(P0, &[SAHEELI])
            .library(P0, &[Card::Island, Card::Mountain])
            .actions(&[
                ME.activates(SAHEELI, 0),
                Resolve,
                ME.done_picking(),
                THEM.life(19),
            ]),
        Scenario::new("Saheeli Rai -2 copies a noncreature artifact and exiles it at end step")
            .battlefield(P0, &[SAHEELI, Prop::Artifact])
            .actions(&[
                ME.activates(SAHEELI, 1),
                Resolve,
                ME.controls(Prop::Artifact, 2),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Prop::Artifact, 1),
            ]),
        Scenario::new("Saheeli Rai -2 exiles the token even after an opponent steals it")
            .interaction(&[Card::Unsummon, Card::Dominate])
            .battlefield(P0, &[SAHEELI, Prop::Vanilla, Card::Island])
            .hand(P0, &[Card::Unsummon])
            .battlefield(P1, &[Card::Island; 5])
            .hand(P1, &[Card::Dominate])
            .actions(&[
                ME.activates(SAHEELI, 1),
                Resolve,
                ME.controls(Prop::Vanilla, 2),
                // Bounce the original so the only remaining Wetland Sambar is the token.
                ME.casts(Card::Unsummon),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.passes(),
                THEM.casts(Card::Dominate),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Saheeli Rai -7 finds up to three artifacts with different names")
            .interaction(&[Card::CogworkersPuzzleknot, Card::BomatCourier])
            .permanents(
                P0,
                &[Permanent::new(SAHEELI).counters(CounterKind::Loyalty, 7)],
            )
            .library(
                P0,
                &[
                    Prop::Artifact,
                    Prop::Artifact,
                    Card::CogworkersPuzzleknot,
                    Card::BomatCourier,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(SAHEELI, 2),
                Resolve,
                ME.picks_up_to(Prop::Artifact),
                ME.picks_up_to(Card::CogworkersPuzzleknot),
                ME.picks_up_to(Card::BomatCourier),
                ME.controls(Prop::Artifact, 1),
                ME.controls(Card::CogworkersPuzzleknot, 1),
                ME.controls(Card::BomatCourier, 1),
                ME.tapped(Prop::Artifact, 0),
                ME.tapped(Card::CogworkersPuzzleknot, 0),
                ME.tapped(Card::BomatCourier, 0),
            ]),
    ];
}
