// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel Avacyn {3}{W}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flash
//! Flying, vigilance
//! When Archangel Avacyn enters, creatures you control gain indestructible until end of turn.
//! When a non-Angel creature you control dies, transform Archangel Avacyn at the beginning of the
//! next upkeep.
//!
//! Avacyn, the Purifier
//! Legendary Creature — Angel, 6/5
//!
//! Flying
//! When this creature transforms into Avacyn, the Purifier, it deals 3 damage to each other
//! creature and each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A non-Angel creature you control dies".
const NON_ANGEL_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Angel)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::ArchangelAvacyn,
    PrintedShape::ArchangelAvacyn,
    &[
        Printed::ArchangelAvacyn
            .keywords(
                Keywords::FLASH
                    .union(Keywords::FLYING)
                    .union(Keywords::VIGILANCE),
            )
            .abilities(&[
                when_enters(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                )),
                Ability::triggered(&NON_ANGEL_DIES).effect(&delay(2)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next())
                    .effect(&transform(this())),
            ]),
        Printed::AvacynThePurifier
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    each_opponent(),
                    Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
                ),
                amount: Amount::Fixed(3),
            })])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Archangel Avacyn blinked by Eldrazi Displacer does not transform from her old trigger",
        )
        .interaction(&[
            Card::EldraziDisplacer,
            Card::LightningBolt,
            Card::SilvercoatLion,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[Card::ArchangelAvacyn, Card::SilvercoatLion, Card::Mountain],
        )
        .hand(P0, &[Card::LightningBolt])
        .library(P0, &[Card::Island; 20])
        .battlefield(
            P1,
            &[
                Card::EldraziDisplacer,
                Card::Wastes,
                Card::Wastes,
                Card::Wastes,
            ],
        )
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::activate(P1, Card::EldraziDisplacer, 0),
            Action::choose(P1, DecisionKind::Target, Card::ArchangelAvacyn),
            Action::cast(P0, Card::LightningBolt),
            Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::LightningBolt),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::SilvercoatLion),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::EldraziDisplacer,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::AvacynThePurifier,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::ArchangelAvacyn,
                count: 1,
            }),
        ]),
        Scenario::new("Three creatures dying at once transform Archangel Avacyn only once")
            .interaction(&[Card::EliteVanguard, Card::SeismicShudder, Card::WallOfRoots])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::ArchangelAvacyn,
                    Card::WallOfRoots,
                    Card::Mountain,
                    Card::Mountain,
                    Card::EliteVanguard,
                    Card::EliteVanguard,
                    Card::EliteVanguard,
                ],
            )
            .hand(P0, &[Card::SeismicShudder])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::SeismicShudder),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Draw,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SeismicShudder),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::EliteVanguard),
                    count: 3,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WallOfRoots,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];
}
